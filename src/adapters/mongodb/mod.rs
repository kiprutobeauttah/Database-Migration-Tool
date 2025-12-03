use async_trait::async_trait;
use chrono::{DateTime, Utc};
use mongodb::{Client, Collection, bson::doc};
use serde::{Deserialize, Serialize};

use crate::adapters::{DatabaseAdapter, LockGuard, MigrationRecord};
use crate::errors::Result;

#[derive(Debug, Serialize, Deserialize)]
struct MongoMigrationRecord {
    version: String,
    name: String,
    applied_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
struct MongoLock {
    lock_id: String,
    acquired_at: DateTime<Utc>,
}

pub struct MongoDbAdapter {
    client: Client,
    database_name: String,
}

#[async_trait]
impl DatabaseAdapter for MongoDbAdapter {
    async fn connect(database_url: &str) -> Result<Self> {
        let client = Client::with_uri_str(database_url).await?;
        
        // Extract database name from URL or use default
        let database_name = database_url
            .split('/')
            .last()
            .and_then(|s| s.split('?').next())
            .unwrap_or("migrations")
            .to_string();
        
        Ok(Self { client, database_name })
    }

    async fn create_migration_table(&self) -> Result<()> {
        let db = self.client.database(&self.database_name);
        
        // Create collection if it doesn't exist
        let collection_names = db.list_collection_names(None).await?;
        if !collection_names.contains(&"schema_migrations".to_string()) {
            db.create_collection("schema_migrations", None).await?;
        }
        
        // Create unique index on version
        let collection: Collection<MongoMigrationRecord> = db.collection("schema_migrations");
        let index = mongodb::IndexModel::builder()
            .keys(doc! { "version": 1 })
            .options(mongodb::options::IndexOptions::builder().unique(true).build())
            .build();
        collection.create_index(index, None).await?;
        
        Ok(())
    }

    async fn acquire_lock(&self) -> Result<LockGuard> {
        let db = self.client.database(&self.database_name);
        let locks: Collection<MongoLock> = db.collection("migration_locks");
        
        let lock = MongoLock {
            lock_id: "migrator".to_string(),
            acquired_at: Utc::now(),
        };
        
        // Try to insert lock document
        match locks.insert_one(&lock, None).await {
            Ok(_) => Ok(LockGuard {
                lock_id: lock.lock_id,
                acquired_at: lock.acquired_at,
            }),
            Err(_) => Err(crate::errors::MigratorError::LockError.into()),
        }
    }

    async fn release_lock(&self, lock: LockGuard) -> Result<()> {
        let db = self.client.database(&self.database_name);
        let locks: Collection<MongoLock> = db.collection("migration_locks");
        
        locks.delete_one(doc! { "lock_id": lock.lock_id }, None).await?;
        Ok(())
    }

    async fn get_applied_migrations(&self) -> Result<Vec<MigrationRecord>> {
        let db = self.client.database(&self.database_name);
        let collection: Collection<MongoMigrationRecord> = db.collection("schema_migrations");
        
        let mut cursor = collection.find(None, None).await?;
        let mut migrations = Vec::new();
        
        use futures::stream::StreamExt;
        while let Some(result) = cursor.next().await {
            let record = result?;
            migrations.push(MigrationRecord {
                version: record.version,
                name: record.name,
                applied_at: record.applied_at,
            });
        }
        
        migrations.sort_by(|a, b| a.applied_at.cmp(&b.applied_at));
        Ok(migrations)
    }

    async fn record_migration(&self, version: &str, name: &str) -> Result<()> {
        let db = self.client.database(&self.database_name);
        let collection: Collection<MongoMigrationRecord> = db.collection("schema_migrations");
        
        let record = MongoMigrationRecord {
            version: version.to_string(),
            name: name.to_string(),
            applied_at: Utc::now(),
        };
        
        collection.insert_one(record, None).await?;
        Ok(())
    }

    async fn remove_migration(&self, version: &str) -> Result<()> {
        let db = self.client.database(&self.database_name);
        let collection: Collection<MongoMigrationRecord> = db.collection("schema_migrations");
        
        collection.delete_one(doc! { "version": version }, None).await?;
        Ok(())
    }

    async fn execute_in_transaction(&self, sql: &str) -> Result<()> {
        // MongoDB doesn't use SQL, this would need to be adapted for MongoDB operations
        // For now, we'll execute as JavaScript code
        let db = self.client.database(&self.database_name);
        db.run_command(doc! { "eval": sql }, None).await?;
        Ok(())
    }

    fn supports_advisory_locks(&self) -> bool {
        true
    }
}
