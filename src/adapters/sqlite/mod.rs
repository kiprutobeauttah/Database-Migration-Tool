use async_trait::async_trait;
use sqlx::{SqlitePool, Row};
use std::fs;
use std::path::PathBuf;
use chrono::{DateTime, Utc};

use crate::adapters::{DatabaseAdapter, LockGuard, MigrationRecord};
use crate::errors::Result;

pub struct SqliteAdapter {
    pool: SqlitePool,
    lock_file: PathBuf,
}

#[async_trait]
impl DatabaseAdapter for SqliteAdapter {
    async fn connect(database_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(database_url).await?;
        let lock_file = PathBuf::from(".migrations.lock");
        Ok(Self { pool, lock_file })
    }

    async fn create_migration_table(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS schema_migrations (
                version TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                applied_at TEXT NOT NULL DEFAULT (datetime('now'))
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn acquire_lock(&self) -> Result<LockGuard> {
        if self.lock_file.exists() {
            return Err(crate::errors::MigratorError::LockError.into());
        }

        fs::write(&self.lock_file, "")?;

        Ok(LockGuard {
            lock_id: self.lock_file.to_string_lossy().to_string(),
            acquired_at: Utc::now(),
        })
    }

    async fn release_lock(&self, _lock: LockGuard) -> Result<()> {
        if self.lock_file.exists() {
            fs::remove_file(&self.lock_file)?;
        }
        Ok(())
    }

    async fn get_applied_migrations(&self) -> Result<Vec<MigrationRecord>> {
        let rows = sqlx::query(
            "SELECT version, name, applied_at FROM schema_migrations ORDER BY applied_at"
        )
        .fetch_all(&self.pool)
        .await?;

        let migrations = rows
            .iter()
            .map(|row| {
                let applied_at_str: String = row.get("applied_at");
                let applied_at = chrono::NaiveDateTime::parse_from_str(&applied_at_str, "%Y-%m-%d %H:%M:%S")
                    .unwrap_or_else(|_| chrono::Utc::now().naive_utc());
                MigrationRecord {
                    version: row.get("version"),
                    name: row.get("name"),
                    applied_at: DateTime::from_naive_utc_and_offset(applied_at, Utc),
                }
            })
            .collect();

        Ok(migrations)
    }

    async fn record_migration(&self, version: &str, name: &str) -> Result<()> {
        sqlx::query("INSERT INTO schema_migrations (version, name) VALUES (?, ?)")
            .bind(version)
            .bind(name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn remove_migration(&self, version: &str) -> Result<()> {
        sqlx::query("DELETE FROM schema_migrations WHERE version = ?")
            .bind(version)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn execute_in_transaction(&self, sql: &str) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(sql).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    fn supports_advisory_locks(&self) -> bool {
        false
    }
}
