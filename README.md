# Migrator-rs

A modular, multi-database migration tool written in Rust with a plugin-style adapter architecture for managing schema changes across different database systems.

## Architecture

### Core Design Principles

This project follows a **modular adapter pattern** where each database system has its own isolated implementation while sharing a common interface. This architecture enables:

- **Extensibility**: Add new database support without modifying existing code
- **Maintainability**: Each adapter is self-contained in its own folder
- **Testability**: Adapters can be tested independently
- **Flexibility**: Enable/disable database support via Cargo features

### Project Structure

```
migrator-8qn/
├── src/
│   ├── adapters/           # Database adapter implementations
│   │   ├── mod.rs          # DatabaseAdapter trait definition
│   │   ├── postgres/       # PostgreSQL adapter
│   │   ├── mysql/          # MySQL adapter  
│   │   ├── sqlite/         # SQLite adapter
│   │   ├── mongodb/        # MongoDB adapter
│   │   ├── cockroachdb/    # CockroachDB adapter
│   │   └── cassandra/      # Cassandra adapter (incomplete)
│   ├── cli.rs              # Command-line interface (clap)
│   ├── core.rs             # Migration runner & business logic
│   ├── parser.rs           # Migration file parser
│   ├── errors.rs           # Error types
│   └── main.rs             # Entry point & adapter routing
└── migrations/             # User migration files
```

### Component Responsibilities

#### 1. DatabaseAdapter Trait (`src/adapters/mod.rs`)

The core abstraction that all database adapters must implement:

```rust
#[async_trait]
pub trait DatabaseAdapter: Send + Sync {
    async fn connect(database_url: &str) -> Result<Self>;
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

#### 2. Adapter Implementations (`src/adapters/*/mod.rs`)

Each adapter folder contains:
- `mod.rs`: Implementation of `DatabaseAdapter` trait
- `README.md`: Database-specific documentation

**Locking Strategies by Database:**
- **PostgreSQL/CockroachDB**: Advisory locks (`pg_try_advisory_lock`)
- **MySQL**: Named locks (`GET_LOCK`/`RELEASE_LOCK`)
- **SQLite**: File-based locks (`.migrations.lock`)
- **MongoDB**: Collection-based locks with unique constraints
- **Cassandra**: Lightweight transactions (LWT) - *incomplete*

#### 3. Core Migration Logic (`src/core.rs`)

Contains the business logic components:
- **MigrationGenerator**: Creates timestamped migration files
- **StateTracker**: Manages applied migration records
- **LockManager**: Handles concurrent execution protection
- **MigrationRunner**: Orchestrates migration execution and rollbacks

#### 4. CLI Interface (`src/cli.rs`)

Defines commands using `clap`:
- `init`: Initialize migration infrastructure
- `new`: Generate migration files
- `status`: Show applied/pending migrations
- `up`: Apply pending migrations
- `down`: Rollback last migration
- `rollback`: Rollback to specific version

#### 5. Parser (`src/parser.rs`)

Parses migration files with `-- migrator:up` and `-- migrator:down` delimiters.

## Database Support Status

| Database | Status | Implementation | Notes |
|----------|--------|----------------|-------|
| **PostgreSQL** | ✅ Complete | Fully tested | Uses advisory locks |
| **MySQL** | ✅ Complete | Fully tested | Uses named locks |
| **SQLite** | ✅ Complete | Fully tested | File-based locking |
| **MongoDB** | ✅ Complete | Needs testing | Document-based migrations |
| **CockroachDB** | ✅ Complete | Needs testing | PostgreSQL wire protocol |
| **Cassandra** | ⚠️ Incomplete | Stub only | Requires scylla driver integration |

## What's Unfinished

### 1. Cassandra Adapter
**Status**: Skeleton implementation only

**What's Missing**:
- Actual scylla driver integration (currently commented out)
- Connection pooling implementation
- CQL query execution
- Lightweight transaction (LWT) lock implementation
- Migration table creation with proper CQL syntax
- Testing with real Cassandra cluster

**To Complete**:
```rust
// Need to uncomment and implement in src/adapters/cassandra/mod.rs
use scylla::{Session, SessionBuilder};

pub struct CassandraAdapter {
    session: Session,  // Currently missing
}
```

### 2. MongoDB Adapter
**Status**: Implementation complete, untested

**What's Missing**:
- Integration tests with real MongoDB instance
- Validation of JavaScript execution via `eval` command
- Testing of collection-based locking under concurrent access
- Error handling for MongoDB-specific edge cases

### 3. CockroachDB Adapter
**Status**: Implementation complete, untested

**What's Missing**:
- Testing with actual CockroachDB cluster
- Validation of distributed advisory locks
- Testing rollback behavior in distributed transactions

### 4. Testing Infrastructure
**What's Missing**:
- Unit tests for each adapter
- Integration tests with Docker containers
- Concurrent migration execution tests
- Rollback scenario tests
- Error handling tests

### 5. Documentation
**What's Missing**:
- Usage examples for each database
- Migration best practices guide
- Troubleshooting guide
- Performance considerations

### 6. Features
**What's Missing**:
- Migration versioning strategies
- Migration dependencies/ordering
- Data migrations (not just schema)
- Migration dry-run improvements
- Better error messages with context

## Adding a New Database Adapter

1. Create folder: `src/adapters/yourdb/`
2. Create `mod.rs` implementing `DatabaseAdapter` trait
3. Add module in `src/adapters/mod.rs`: `pub mod yourdb;`
4. Update `parse_database_url()` in `src/main.rs`
5. Update `create_adapter()` in `src/main.rs`
6. Add dependencies to `Cargo.toml`
7. Add feature flag (optional)
8. Create `README.md` documenting the adapter

## Building

```bash
# Build with all default features
cargo build --release

# Build with specific database support
cargo build --no-default-features --features postgres,mysql

# Build with Cassandra (requires implementation)
cargo build --features cassandra
```

## Contributing

Contributions welcome, especially for:
- Completing the Cassandra adapter
- Adding tests for MongoDB and CockroachDB
- Writing integration tests
- Improving error messages
- Adding new database adapters

## BEAUTTAH K.