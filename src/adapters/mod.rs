// Adapters module for database-specific implementations

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use crate::errors::Result;

/// Record of an applied migration
#[derive(Debug, Clone)]
pub struct MigrationRecord {
    pub version: String,
    pub name: String,
    pub applied_at: DateTime<Utc>,
}

/// Lock guard for database operations
#[derive(Debug)]
pub struct LockGuard {
    pub lock_id: String,
    pub acquired_at: DateTime<Utc>,
}

/// Database adapter trait for different database backends
#[async_trait]
pub trait DatabaseAdapter: Send + Sync {
    /// Connect to the database
    async fn connect(database_url: &str) -> Result<Self> where Self: Sized;
    
    /// Create the schema_migrations table
    async fn create_migration_table(&self) -> Result<()>;
    
    /// Acquire a lock for migration operations
    async fn acquire_lock(&self) -> Result<LockGuard>;
    
    /// Release the lock
    async fn release_lock(&self, lock: LockGuard) -> Result<()>;
    
    /// Get all applied migrations
    async fn get_applied_migrations(&self) -> Result<Vec<MigrationRecord>>;
    
    /// Record a migration as applied
    async fn record_migration(&self, version: &str, name: &str) -> Result<()>;
    
    /// Remove a migration record
    async fn remove_migration(&self, version: &str) -> Result<()>;
    
    /// Execute SQL in a transaction
    async fn execute_in_transaction(&self, sql: &str) -> Result<()>;
    
    /// Check if the adapter supports advisory locks
    fn supports_advisory_locks(&self) -> bool;
}

// Database adapter modules
pub mod postgres;
pub mod mysql;
pub mod sqlite;
pub mod mongodb;
pub mod cassandra;
pub mod cockroachdb;
