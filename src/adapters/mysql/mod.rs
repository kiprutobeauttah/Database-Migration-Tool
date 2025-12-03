use async_trait::async_trait;
use sqlx::{MySqlPool, Row};
use chrono::{DateTime, Utc};

use crate::adapters::{DatabaseAdapter, LockGuard, MigrationRecord};
use crate::errors::Result;

pub struct MySqlAdapter {
    pool: MySqlPool,
}

#[async_trait]
impl DatabaseAdapter for MySqlAdapter {
    async fn connect(database_url: &str) -> Result<Self> {
        let pool = MySqlPool::connect(database_url).await?;
        Ok(Self { pool })
    }

    async fn create_migration_table(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS schema_migrations (
                version VARCHAR(255) PRIMARY KEY,
                name VARCHAR(255) NOT NULL,
                applied_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn acquire_lock(&self) -> Result<LockGuard> {
        let result: Option<i32> = sqlx::query_scalar("SELECT GET_LOCK('migrator', 30)")
            .fetch_one(&self.pool)
            .await?;

        if result != Some(1) {
            return Err(crate::errors::MigratorError::LockError.into());
        }

        Ok(LockGuard {
            lock_id: "migrator".to_string(),
            acquired_at: Utc::now(),
        })
    }

    async fn release_lock(&self, _lock: LockGuard) -> Result<()> {
        sqlx::query("SELECT RELEASE_LOCK('migrator')")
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
        true
    }
}
