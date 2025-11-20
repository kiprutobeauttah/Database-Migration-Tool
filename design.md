# Design Document

## Overview

Migrator-rs is a Rust-based database migration tool that provides a robust CLI for managing schema changes across PostgreSQL, MySQL, and SQLite databases. The architecture emphasizes modularity through trait-based abstractions, transaction safety, and concurrent execution protection using advisory locks.

The tool follows a layered architecture:
- CLI layer (user interaction via clap)
- Core business logic (migration orchestration)
- Database abstraction layer (trait-based adapters)
- File system layer (migration file management)

## Architecture

### High-Level Component Diagram

```mermaid
graph TD
    CLI[CLI Interface] --> Commander[Command Handler]
    Commander --> MigrationRunner[Migration Runner]
    Commander --> MigrationGenerator[Migration Generator]
    Commander --> StatusReporter[Status Reporter]
    
    MigrationRunner --> Parser[Migration Parser]
    MigrationRunner --> Tracker[State Tracker]
    MigrationRunner --> Lock[Lock Manager]
    
    Tracker --> Adapter[Database Adapter Trait]
    Lock --> Adapter
    
    Adapter --> PG[PostgreSQL Adapter]
    Adapter --> MySQL[MySQL Adapter]
    Adapter --> SQLite[SQLite Adapter]
    
    Parser --> FS[File System]
    MigrationGenerator --> FS
```

### Technology Stack

- **clap** (v4.x): CLI argument parsing with derive macros
- **sqlx** (v0.7.x): Async database driver with compile-time query checking
- **tokio** (v1.x): Async runtime
- **chrono** (v0.4.x): Timestamp generation for migration files
- **anyhow**: Application-level error handling
- **thiserror**: Library-level error types
- **colored** (v2.x): Terminal output formatting
- **serde** (v1.x): Configuration file parsing (TOML)

## Components and Interfaces

### 1. CLI Interface

**Responsibility**: Parse command-line arguments and route to appropriate handlers

**Commands**:
- `init --database <url>`: Initialize migration support
- `new <name>`: Create new migration file
- `status`: Display migration status
- `up [--dry-run]`: Run pending migrations
- `down`: Rollback last migration
- `rollback --to <version>`: Rollback to specific version

**Implementation**:
```rust
#[derive(Parser)]
#[command(name = "migrator")]
#[command(about = "Database migration tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init { database_url: String },
    New { name: String },
    Status,
    Up { 
        #[arg(long)]
        dry_run: bool 
    },
    Down,
    Rollback { 
        #[arg(long)]
        to: String 
    },
}
```

### 2. Database Adapter Trait

**Responsibility**: Abstract database operations across different systems

**Interface**:
```rust
#[async_trait]
pub trait DatabaseAdapter: Send + Sync {
    async fn connect(url: &str) -> Result<Self> where Self: Sized;
    async fn create_migration_table(&self) -> Result<()>;
    async fn acquire_lock(&self) -> Result<LockGuard>;
    async fn release_lock(&self, guard: LockGuard) -> Result<()>;
    async fn get_applied_migrations(&self) -> Result<Vec<MigrationRecord>>;
    async fn record_migration(&self, version: &str, name: &str) -> Result<()>;
    async fn remove_migration(&self, version: &str) -> Result<()>;
    async fn execute_in_transaction(&self, sql: &str) -> Result<()>;
    fn supports_advisory_locks(&self) -> bool;
}
```

**Implementations**:
- `PostgresAdapter`: Uses `pg_advisory_lock` for locking
- `MySqlAdapter`: Uses `GET_LOCK()` for locking
- `SqliteAdapter`: Uses file-based locking (no advisory locks)

### 3. Migration Parser

**Responsibility**: Read and parse migration files

**Migration File Format**:
```sql
-- migrator:up
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    email VARCHAR(255) NOT NULL
);

-- migrator:down
DROP TABLE users;
```

**Interface**:
```rust
pub struct MigrationParser;

impl MigrationParser {
    pub fn parse_file(path: &Path) -> Result<Migration>;
    pub fn extract_version(filename: &str) -> Result<String>;
    pub fn scan_directory(dir: &Path) -> Result<Vec<MigrationFile>>;
}

pub struct Migration {
    pub version: String,
    pub name: String,
    pub up_sql: String,
    pub down_sql: String,
}
```

### 4. Migration Runner

**Responsibility**: Orchestrate migration execution with transaction safety

**Interface**:
```rust
pub struct MigrationRunner {
    adapter: Box<dyn DatabaseAdapter>,
    parser: MigrationParser,
    tracker: StateTracker,
}

impl MigrationRunner {
    pub async fn run_pending(&self, dry_run: bool) -> Result<Vec<String>>;
    pub async fn rollback_last(&self) -> Result<String>;
    pub async fn rollback_to(&self, version: &str) -> Result<Vec<String>>;
}
```

**Execution Flow**:
1. Acquire advisory lock
2. Query applied migrations from tracking table
3. Scan migration directory for files
4. Identify pending migrations
5. For each pending migration:
   - Parse migration file
   - Execute up SQL in transaction
   - Record in tracking table
   - Commit transaction
6. Release advisory lock

### 5. Migration Generator

**Responsibility**: Create timestamped migration file templates

**Interface**:
```rust
pub struct MigrationGenerator {
    migrations_dir: PathBuf,
}

impl MigrationGenerator {
    pub fn create(&self, name: &str) -> Result<PathBuf>;
    fn generate_timestamp() -> String;
    fn generate_template() -> String;
}
```

**Template**:
```sql
-- Migration: {name}
-- Created: {timestamp}

-- migrator:up


-- migrator:down

```

### 6. State Tracker

**Responsibility**: Query and update migration tracking table

**Interface**:
```rust
pub struct StateTracker {
    adapter: Box<dyn DatabaseAdapter>,
}

impl StateTracker {
    pub async fn get_applied(&self) -> Result<Vec<MigrationRecord>>;
    pub async fn record(&self, migration: &Migration) -> Result<()>;
    pub async fn remove(&self, version: &str) -> Result<()>;
}

pub struct MigrationRecord {
    pub version: String,
    pub name: String,
    pub applied_at: DateTime<Utc>,
}
```

### 7. Lock Manager

**Responsibility**: Manage concurrent execution protection

**Interface**:
```rust
pub struct LockManager {
    adapter: Box<dyn DatabaseAdapter>,
}

impl LockManager {
    pub async fn acquire(&self) -> Result<LockGuard>;
    pub async fn release(&self, guard: LockGuard) -> Result<()>;
}

pub struct LockGuard {
    lock_id: i64,
    acquired_at: DateTime<Utc>,
}
```

**Lock Strategy**:
- PostgreSQL: `SELECT pg_advisory_lock(hash('migrator'))`
- MySQL: `SELECT GET_LOCK('migrator', timeout)`
- SQLite: File-based lock using `flock` on `.migrations.lock`

## Data Models

### Migration Tracking Table Schema

**PostgreSQL/MySQL**:
```sql
CREATE TABLE schema_migrations (
    version VARCHAR(255) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    applied_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

**SQLite**:
```sql
CREATE TABLE schema_migrations (
    version TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
```

### Configuration File (Optional)

**migrator.toml**:
```toml
[database]
url = "postgres://localhost/mydb"

[migrations]
directory = "migrations"

[behavior]
auto_create_table = true
lock_timeout_seconds = 30
```

## Error Handling

### Error Types

```rust
#[derive(thiserror::Error, Debug)]
pub enum MigratorError {
    #[error("Database connection failed: {0}")]
    ConnectionError(String),
    
    #[error("Migration file not found: {0}")]
    FileNotFound(String),
    
    #[error("Migration parsing failed: {0}")]
    ParseError(String),
    
    #[error("Migration execution failed: {0}")]
    ExecutionError(String),
    
    #[error("Lock acquisition failed: migrations in progress")]
    LockError,
    
    #[error("Invalid migration version: {0}")]
    InvalidVersion(String),
    
    #[error("No migrations to rollback")]
    NoMigrationsApplied,
}
```

### Error Recovery Strategy

1. **Connection Errors**: Retry with exponential backoff (max 3 attempts)
2. **Lock Errors**: Wait and retry (max 30 seconds)
3. **Execution Errors**: Rollback transaction, preserve state, display SQL error
4. **Parse Errors**: Fail fast with file path and line number

## Testing Strategy

### Unit Tests

- Migration parser: Test file parsing with various SQL formats
- Version extraction: Test timestamp parsing from filenames
- Lock manager: Test lock acquisition and release
- Database adapters: Test SQL generation for each database type

### Integration Tests

- End-to-end migration flow: init → new → up → down
- Transaction rollback: Verify failed migrations don't corrupt state
- Concurrent execution: Test lock prevents simultaneous runs
- Multi-database: Run same migrations against PostgreSQL, MySQL, SQLite

### Test Database Setup

Use Docker containers for integration tests:
```yaml
services:
  postgres:
    image: postgres:15
    environment:
      POSTGRES_PASSWORD: test
  mysql:
    image: mysql:8
    environment:
      MYSQL_ROOT_PASSWORD: test
```

### Test Utilities

```rust
pub mod test_helpers {
    pub async fn setup_test_db(db_type: DbType) -> TestDatabase;
    pub async fn create_test_migration(dir: &Path, name: &str) -> PathBuf;
    pub fn assert_migration_applied(db: &TestDatabase, version: &str);
}
```

## Performance Considerations

1. **Connection Pooling**: Use sqlx connection pools (max 5 connections)
2. **Batch Operations**: Execute multiple migrations in sequence without reconnecting
3. **File Caching**: Cache parsed migrations in memory during execution
4. **Lock Timeout**: Configurable timeout for lock acquisition (default 30s)

## Security Considerations

1. **SQL Injection**: Use parameterized queries for all tracking table operations
2. **Connection Strings**: Support environment variables for sensitive credentials
3. **File Permissions**: Create migration files with 0644 permissions
4. **Transaction Isolation**: Use READ COMMITTED isolation level

## Future Enhancements (Out of Scope for v1.0)

- Migration templating (generate common patterns)
- Schema visualization (ER diagrams)
- Dependency checking between migrations
- Migration squashing (combine multiple migrations)
- Checksum verification for migration files
- Migration hooks (pre/post execution scripts)
