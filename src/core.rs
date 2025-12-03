// Core module for migration runner and business logic

use std::fs;
use std::path::PathBuf;
use chrono::Utc;
use crate::adapters::{DatabaseAdapter, LockGuard, MigrationRecord};
use crate::parser::MigrationParser;
use crate::errors::{MigratorError, Result};

/// Migration file generator
pub struct MigrationGenerator {
    migrations_dir: PathBuf,
}

impl MigrationGenerator {
    pub fn new(migrations_dir: PathBuf) -> Self {
        Self { migrations_dir }
    }

    /// Generate timestamp in YYYYMMDD_HHMMSS format
    fn generate_timestamp(&self) -> String {
        Utc::now().format("%Y%m%d_%H%M%S").to_string()
    }

    /// Generate migration template
    fn generate_template(&self) -> String {
        r#"-- migrator:up

-- migrator:down
"#
        .to_string()
    }

    /// Create a new migration file
    pub fn create(&self, name: &str) -> Result<PathBuf> {
        // Create migrations directory if it doesn't exist
        if !self.migrations_dir.exists() {
            fs::create_dir_all(&self.migrations_dir)?;
        }

        let timestamp = self.generate_timestamp();
        let filename = format!("{}_{}.sql", timestamp, name);
        let filepath = self.migrations_dir.join(filename);

        let template = self.generate_template();
        fs::write(&filepath, template)?;

        Ok(filepath)
    }
}

/// State tracker for applied migrations
pub struct StateTracker<'a> {
    adapter: &'a dyn DatabaseAdapter,
}

impl<'a> StateTracker<'a> {
    pub fn new(adapter: &'a dyn DatabaseAdapter) -> Self {
        Self { adapter }
    }

    pub async fn get_applied(&self) -> Result<Vec<MigrationRecord>> {
        self.adapter.get_applied_migrations().await
    }

    pub async fn record(&self, version: &str, name: &str) -> Result<()> {
        self.adapter.record_migration(version, name).await
    }

    pub async fn remove(&self, version: &str) -> Result<()> {
        self.adapter.remove_migration(version).await
    }
}

/// Lock manager for migration operations
pub struct LockManager<'a> {
    adapter: &'a dyn DatabaseAdapter,
}

impl<'a> LockManager<'a> {
    pub fn new(adapter: &'a dyn DatabaseAdapter) -> Self {
        Self { adapter }
    }

    pub async fn acquire(&self) -> Result<LockGuard> {
        self.adapter.acquire_lock().await
    }

    pub async fn release(&self, lock: LockGuard) -> Result<()> {
        self.adapter.release_lock(lock).await
    }
}

/// Migration runner
pub struct MigrationRunner<'a> {
    adapter: &'a dyn DatabaseAdapter,
    parser: MigrationParser,
    tracker: StateTracker<'a>,
    lock_manager: LockManager<'a>,
}

impl<'a> MigrationRunner<'a> {
    pub fn new(adapter: &'a dyn DatabaseAdapter, migrations_dir: PathBuf) -> Self {
        let parser = MigrationParser::new(migrations_dir);
        let tracker = StateTracker::new(adapter);
        let lock_manager = LockManager::new(adapter);

        Self {
            adapter,
            parser,
            tracker,
            lock_manager,
        }
    }

    /// Run all pending migrations
    pub async fn run_pending(&self, dry_run: bool) -> Result<Vec<String>> {
        let lock = if !dry_run {
            Some(self.lock_manager.acquire().await?)
        } else {
            None
        };

        let result = self.run_pending_internal(dry_run).await;

        if let Some(lock) = lock {
            self.lock_manager.release(lock).await?;
        }

        result
    }

    async fn run_pending_internal(&self, dry_run: bool) -> Result<Vec<String>> {
        let applied = self.tracker.get_applied().await?;
        let applied_versions: Vec<String> = applied.iter().map(|m| m.version.clone()).collect();

        let all_migrations = self.parser.scan_directory()?;
        let pending: Vec<_> = all_migrations
            .iter()
            .filter(|m| !applied_versions.contains(&m.version))
            .collect();

        let mut applied_versions = Vec::new();

        for migration_file in pending {
            let migration = self.parser.parse_file(&migration_file.path)?;

            if dry_run {
                println!("[DRY RUN] Would apply migration: {} - {}", migration.version, migration.name);
                println!("SQL:\n{}", migration.up_sql);
            } else {
                self.adapter.execute_in_transaction(&migration.up_sql).await?;
                self.tracker.record(&migration.version, &migration.name).await?;
                applied_versions.push(migration.version.clone());
            }
        }

        Ok(applied_versions)
    }

    /// Rollback the last applied migration
    pub async fn rollback_last(&self) -> Result<String> {
        let lock = self.lock_manager.acquire().await?;
        let result = self.rollback_last_internal().await;
        self.lock_manager.release(lock).await?;
        result
    }

    async fn rollback_last_internal(&self) -> Result<String> {
        let mut applied = self.tracker.get_applied().await?;

        if applied.is_empty() {
            return Err(MigratorError::NoMigrationsApplied.into());
        }

        // Sort by applied_at to get the most recent
        applied.sort_by(|a, b| b.applied_at.cmp(&a.applied_at));
        let last = &applied[0];

        // Find the migration file
        let all_migrations = self.parser.scan_directory()?;
        let migration_file = all_migrations
            .iter()
            .find(|m| m.version == last.version)
            .ok_or_else(|| MigratorError::FileNotFound(format!("Migration file for version {}", last.version)))?;

        let migration = self.parser.parse_file(&migration_file.path)?;

        self.adapter.execute_in_transaction(&migration.down_sql).await?;
        self.tracker.remove(&migration.version).await?;

        Ok(migration.version)
    }

    /// Rollback to a specific version
    pub async fn rollback_to(&self, target_version: &str) -> Result<Vec<String>> {
        let lock = self.lock_manager.acquire().await?;
        let result = self.rollback_to_internal(target_version).await;
        self.lock_manager.release(lock).await?;
        result
    }

    async fn rollback_to_internal(&self, target_version: &str) -> Result<Vec<String>> {
        let mut applied = self.tracker.get_applied().await?;

        // Validate target version exists
        if !applied.iter().any(|m| m.version == target_version) {
            return Err(MigratorError::InvalidVersion(target_version.to_string()).into());
        }

        // Sort by applied_at in reverse to rollback in correct order
        applied.sort_by(|a, b| b.applied_at.cmp(&a.applied_at));

        let mut rolled_back = Vec::new();
        let all_migrations = self.parser.scan_directory()?;

        for record in applied {
            if record.version == target_version {
                break;
            }

            let migration_file = all_migrations
                .iter()
                .find(|m| m.version == record.version)
                .ok_or_else(|| MigratorError::FileNotFound(format!("Migration file for version {}", record.version)))?;

            let migration = self.parser.parse_file(&migration_file.path)?;

            self.adapter.execute_in_transaction(&migration.down_sql).await?;
            self.tracker.remove(&migration.version).await?;
            rolled_back.push(migration.version);
        }

        Ok(rolled_back)
    }
}

