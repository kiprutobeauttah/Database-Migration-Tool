# Database Adapters

This directory contains database-specific adapter implementations for the migration tool.

## Supported Databases

| Database | Status | Advisory Locks | Transactions | Notes |
|----------|--------|----------------|--------------|-------|
| **PostgreSQL** | ✅ Complete | ✅ Yes | ✅ Yes | Full ACID support |
| **MySQL** | ✅ Complete | ✅ Yes (Named) | ✅ Yes | Named locks |
| **SQLite** | ✅ Complete | ⚠️ File-based | ✅ Yes | Embedded database |
| **MongoDB** | ✅ Complete | ✅ Yes (Collection) | ⚠️ Limited | NoSQL document store |
| **CockroachDB** | ✅ Complete | ✅ Yes | ✅ Yes | Distributed SQL |
| **Cassandra** | 🚧 Partial | ⚠️ LWT | ⚠️ Limited | Requires implementation |

## Architecture

Each adapter implements the `DatabaseAdapter` trait defined in `mod.rs`:

```rust
#[async_trait]
pub trait DatabaseAdapter: Send + Sync {
    async fn connect(database_url: &str) -> Result<Self> where Self: Sized;
    async fn create_migration_table(&self) -> Result<()>;
    async fn acquire_lock(&self) -> Result<LockGuard>;
    async fn release_lock(&self, lock: LockGuard) -> Result<()>;
    async fn get_applied_migrations(&self) -> Result<Vec<MigrationRecord>>;
    async fn record_migration(&self, version: &str, name: &str) -> Result<()>;
    async fn remove_migration(&self, version: &str) -> Result<()>;
    async fn execute_in_transaction(&self, sql: &str) -> Result<()>;
    fn supports_advisory_locks(&self) -> bool;
}
```

## Adding a New Adapter

1. Create a new folder: `src/adapters/yourdb/`
2. Create `mod.rs` with your adapter implementation
3. Implement the `DatabaseAdapter` trait
4. Add module declaration in `src/adapters/mod.rs`
5. Add dependencies to `Cargo.toml`
6. Create a README.md documenting your adapter

## Connection String Formats

- **PostgreSQL**: `postgresql://user:pass@host:5432/db`
- **MySQL**: `mysql://user:pass@host:3306/db`
- **SQLite**: `sqlite://path/to/db.sqlite`
- **MongoDB**: `mongodb://user:pass@host:27017/db`
- **CockroachDB**: `postgresql://user:pass@host:26257/db`
- **Cassandra**: `cassandra://host:9042/keyspace`
