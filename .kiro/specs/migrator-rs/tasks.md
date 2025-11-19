# Implementation Plan

- [x] 1. Set up Rust project structure and dependencies





  - Initialize Cargo project with `cargo init --name migrator`
  - Add dependencies to Cargo.toml: clap, sqlx, tokio, chrono, anyhow, thiserror, colored, serde
  - Configure sqlx features for postgres, mysql, and sqlite
  - Create module structure: cli, core, adapters, parser, errors
  - _Requirements: 1.1, 1.2_

- [x] 2. Implement error types and result aliases





  - Define MigratorError enum with thiserror derive macro
  - Create error variants for connection, file, parse, execution, lock, and version errors
  - Define Result type alias for anyhow::Result
  - _Requirements: 10.1, 10.2, 10.3, 10.4_

- [ ] 3. Implement CLI interface with clap







  - Create Cli struct with Parser derive
  - Define Commands enum with Init, New, Status, Up, Down, and Rollback variants
  - Add command-specific arguments (database_url, name, dry_run flag, to version)
  - Implement main function to parse args and route to command handlers
  - _Requirements: 1.1, 2.1, 3.1, 4.1, 5.1, 6.1, 9.1_


- [ ] 4. Create database adapter trait and common types


  - Define DatabaseAdapter trait with async methods
  - Create MigrationRecord struct with version, name, and applied_at fields
  - Create LockGuard struct with lock_id and acquired_at fields
  - Define trait methods: connect, create_migration_table, acquire_lock, release_lock, get_applied_migrations, record_migration, remove_migration, execute_in_transaction
  - _Requirements: 7.1, 7.2, 7.3, 7.4_



-



- [ ] 5. Implement PostgreSQL adapter
- [ ] 5.1 Create PostgresAdapter struct with sqlx PgPool

  - Implement connect method using sqlx::PgPool::connect
  - Implement create_migration_table with PostgreSQL-specific SQL

  - _Requirements: 7.1, 1.1_

-



- [ ] 5.2 Implement PostgreSQL locking mechanism

  - Implement acquire_lock using pg_advisory_lock with hash of 'migrator'
  - Implement release_lock using pg_advisory_unlock
  - Set supports_advisory_locks to return true
  - _Requirements: 8.1, 8.2, 8.3_


- [ ] 5.3 Implement PostgreSQL migration tracking operations



  - Implement get_applied_migrations to query schema_migrations table

  - Implement record_migration to insert into schema_migrations

  - _Requirements: 3.1, 4.3, 5.3r
delete from schema_migrations
  - Implement execute_in_transaction using sqlx transactions
  - _Requirements: 3.1, 4.3, 5.3_

- [ ] 6. Implement MySQL adapter

- [ ] 6.1 Create MySqlAdapter struct with sqlx MySqlPool
  - Implement connect method using sqlx::MySqlPool::connect
  - Implement create_migration_table with MySQL-specific SQL
  - _Requirements: 7.2, 1.1_

- [ ] 6.2 Implement MySQL locking mechanism

  - Implement acquire_lock using GET_LOCK function with 30 second timeout
  - Implement release_lock using RELEASE_LOCK function
  - Set supports_advisory_locks to return true
  - _Requirements: 8.1, 8.2, 8.3_

- [ ] 6.3 Implement MySQL migration tracking operations
  - Implement get_applied_migrations to query schema_migrations table
  - Implement record_migration to insert into schema_migrations
  - Implement remove_migration to delete from schema_migrations
  - Implement execute_in_transaction using sqlx transactions
  - _Requirements: 3.1, 4.3, 5.3_

- [ ] 7. Implement SQLite adapter
- [ ] 7.1 Create SqliteAdapter struct with sqlx SqlitePool
  - Implement connect method using sqlx::SqlitePool::connect
  - Implement create_migration_table with SQLite-specific SQL
  - _Requirements: 7.3, 1.1_

- [ ] 7.2 Implement SQLite file-based locking
  - Implement acquire_lock using file system lock on .migrations.lock file
  - Implement release_lock by removing lock file
  - Set supports_advisory_locks to return false
  - _Requirements: 8.1, 8.2, 8.3_

- [ ] 7.3 Implement SQLite migration tracking operations
  - Implement get_applied_migrations to query schema_migrations table
  - Implement record_migration to insert into schema_migrations
  - Implement remove_migration to delete from schema_migrations
  - Implement execute_in_transaction using sqlx transactions
  - _Requirements: 3.1, 4.3, 5.3_

- [ ] 8. Implement migration file parser
- [ ] 8.1 Create MigrationParser struct and Migration struct
  - Define Migration struct with version, name, up_sql, and down_sql fields
  - Define MigrationFile struct with path and version fields
  - _Requirements: 2.2, 4.1_

- [ ] 8.2 Implement migration file parsing logic
  - Implement parse_file to read file and split on "-- migrator:up" and "-- migrator:down" delimiters
  - Implement extract_version to parse timestamp from filename (YYYYMMDD_HHMMSS format)
  - Handle parsing errors with descriptive messages including file path
  - _Requirements: 2.1, 10.4_

- [ ] 8.3 Implement migration directory scanning
  - Implement scan_directory to read all .sql files from migrations directory
  - Sort migration files by version (timestamp) in chronological order
  - Return list of MigrationFile structs
  - _Requirements: 3.2, 4.1_

- [ ] 9. Implement migration generator
- [ ] 9.1 Create MigrationGenerator struct
  - Add migrations_dir field as PathBuf
  - Implement new method to initialize with migrations directory path
  - _Requirements: 2.3_

- [ ] 9.2 Implement migration file creation
  - Implement generate_timestamp using chrono to create YYYYMMDD_HHMMSS format
  - Implement generate_template to create SQL template with up/down sections
  - Implement create method to write timestamped file with name to migrations directory
  - Return PathBuf of created file
  - _Requirements: 2.1, 2.2, 2.3, 2.4_

- [ ] 10. Implement state tracker
  - Create StateTracker struct with DatabaseAdapter reference
  - Implement get_applied to call adapter's get_applied_migrations
  - Implement record to call adapter's record_migration with version and name
  - Implement remove to call adapter's remove_migration with version
  - _Requirements: 3.1, 4.3, 5.3_

- [ ] 11. Implement lock manager
  - Create LockManager struct with DatabaseAdapter reference
  - Implement acquire to call adapter's acquire_lock and return LockGuard
  - Implement release to call adapter's release_lock with LockGuard
  - Handle lock acquisition failures with LockError
  - _Requirements: 8.1, 8.2, 8.3, 8.4_

- [ ] 12. Implement migration runner core logic
- [ ] 12.1 Create MigrationRunner struct
  - Add fields for adapter, parser, tracker, and lock_manager
  - Implement new method to initialize with dependencies
  - _Requirements: 4.1, 5.1, 9.1_

- [ ] 12.2 Implement run_pending method for up migrations
  - Acquire lock using lock_manager
  - Get applied migrations from state tracker
  - Scan migrations directory using parser
  - Identify pending migrations by comparing scanned vs applied
  - For each pending migration in order: parse file, execute up SQL in transaction, record in tracker
  - Release lock when complete or on error
  - Return list of applied migration versions
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [ ] 12.3 Implement dry-run mode for run_pending
  - Add dry_run parameter to run_pending method
  - When dry_run is true, parse and display SQL without executing
  - Skip transaction execution and tracking table updates in dry-run mode
  - _Requirements: 6.1, 6.2, 6.3, 6.4_

- [ ] 12.4 Implement rollback_last method
  - Acquire lock using lock_manager
  - Get applied migrations from state tracker
  - Identify most recent migration by sorting by applied_at timestamp
  - Parse migration file and execute down SQL in transaction
  - Remove migration record from tracker
  - Release lock when complete or on error
  - Handle case when no migrations are applied with NoMigrationsApplied error
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ] 12.5 Implement rollback_to method
  - Acquire lock using lock_manager
  - Get applied migrations from state tracker
  - Identify migrations applied after target version
  - Validate target version exists in applied migrations
  - For each migration in reverse chronological order: parse file, execute down SQL in transaction, remove from tracker
  - Release lock when complete or on error
  - Return list of rolled back migration versions
  - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_

- [ ] 13. Implement command handlers
- [ ] 13.1 Implement init command handler
  - Parse database URL to determine database type (postgres, mysql, sqlite)
  - Create appropriate database adapter based on URL scheme
  - Call adapter's create_migration_table method
  - Create migrations directory if it doesn't exist
  - Display confirmation message with migrations directory path
  - Handle case when table already exists gracefully
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 7.5_

- [ ] 13.2 Implement new command handler
  - Create MigrationGenerator with migrations directory
  - Call generator's create method with migration name
  - Display created file path with colored output
  - _Requirements: 2.1, 2.2, 2.3, 2.4_

- [ ] 13.3 Implement status command handler
  - Create database adapter from connection string
  - Create StateTracker with adapter
  - Get applied migrations from tracker
  - Scan migrations directory using parser
  - Display table showing each migration with status (applied/pending) and timestamp
  - Use colored output for visual distinction
  - _Requirements: 3.1, 3.2, 3.3, 3.4_

- [ ] 13.4 Implement up command handler
  - Create database adapter from connection string
  - Create MigrationRunner with adapter and dependencies
  - Call run_pending with dry_run flag from CLI args
  - Display summary of applied migrations with colored output
  - Handle execution errors with descriptive messages
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5, 6.1, 6.2, 6.3, 6.4, 10.1, 10.2_

- [ ] 13.5 Implement down command handler
  - Create database adapter from connection string
  - Create MigrationRunner with adapter and dependencies
  - Call rollback_last method
  - Display rolled back migration with colored output
  - Handle case when no migrations are applied
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ] 13.6 Implement rollback command handler
  - Create database adapter from connection string
  - Create MigrationRunner with adapter and dependencies
  - Call rollback_to with target version from CLI args
  - Display summary of rolled back migrations with colored output
  - Handle invalid target version errors
  - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_

- [ ] 14. Add colored terminal output formatting
  - Use colored crate to format success messages in green
  - Format error messages in red
  - Format pending migrations in yellow
  - Format applied migrations in green
  - Format dry-run output in cyan
  - _Requirements: 1.4, 2.4, 3.3, 4.5, 5.3, 9.5_

- [ ] 15. Implement connection string parsing and validation
  - Create helper function to parse database URL and extract scheme
  - Validate URL format and return descriptive error for invalid URLs
  - Support postgres://, mysql://, and sqlite:// schemes
  - Return appropriate error message listing supported database types
  - _Requirements: 7.1, 7.2, 7.3, 7.5, 10.3_

- [ ] 16. Create integration tests
  - Set up test utilities for creating test databases
  - Write integration test for full migration flow: init → new → up → down
  - Write test for concurrent execution protection using locks
  - Write test for transaction rollback on migration failure
  - Write tests for each database type (PostgreSQL, MySQL, SQLite)
  - _Requirements: 1.1, 2.1, 4.1, 5.1, 8.1, 8.4_

- [ ] 17. Add documentation and examples
  - Create README.md with installation instructions
  - Document all CLI commands with examples
  - Add example migration files
  - Document supported database connection string formats
  - Create CONTRIBUTING.md with development setup
  - _Requirements: All_
