use async_trait::async_trait;
use sqlx::{PgPool, Row};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use chrono::{DateTime, Utc};

use crate::adapters::{DatabaseAdapter, LockGuard, MigrationRecord};
use crate::errors::Result;

pub struct CockroachDbAdapter {
    pool: PgPool,
}

#[async_trait]
impl DatabaseAdapter for CockroachDbAdapter {
    async fn connect(database_url: &str) -> Result<Self> {
        // CockroachDB uses PostgreSQL wire protocol
        let pool = PgPool::connect(database_url).await?;
        Ok(Self { pool })
    }

    async fn create_migration_table(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS schema_migrations (
                version VARCHAR(255) PRIMARY KEY,
                name VARCHAR(255) NOT NULL,
                applied_at TIMESTAMP NOT NULL DEFAULT now()
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn acquire_lock(&self) -> Result<LockGuard> {
        let mut hasher = DefaultHasher::new();
        "migrator".hash(&mut hasher);
        let lock_id = hasher.finish() as i64;

        // CockroachDB supports PostgreSQL advisory locks
        let result: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
            .bind(lock_id)
            .fetch_one(&self.pool)
            .await?;

        if !result {
            return Err(crate::errors::MigratorError::LockError.into());
        }

        Ok(LockGuard {
            lock_id: lock_id.to_string(),
            acquired_at: Utc::now(),
        })
    }

    async fn release_lock(&self, lock: LockGuard) -> Result<()> {
        let lock_id: i64 = lock.lock_id.parse()?;
        sqlx::query("SELECT pg_advisory_unlock($1)")
            .bind(lock_id)
            .execute(&self.pool)
            .await?;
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
                let applied_at: chrono::NaiveDateTime = row.get("applied_at");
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
        sqlx::query("INSERT INTO schema_migrations (version, name) VALUES ($1, $2)")
            .bind(version)
            .bind(name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn remove_migration(&self, version: &str) -> Result<()> {
        sqlx::query("DELETE FROM schema_migrations WHERE version = $1")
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
        true
    }
}
