# Requirements Document

## Introduction

Migrator-rs is a database migration tool written in Rust that provides a CLI interface for managing database schema changes across multiple database systems. The tool enables developers to create, track, execute, and rollback database migrations safely with support for PostgreSQL, MySQL, and SQLite. It emphasizes transaction safety, concurrent execution protection, and developer-friendly workflows.

## Glossary

- **Migration Tool**: The Migrator-rs application that manages database schema changes
- **Migration File**: A timestamped SQL file containing up (forward) and down (rollback) migration statements
- **Migration Tracking Table**: A database table that records which migrations have been applied
- **Database Adapter**: An abstraction layer that provides a consistent interface across different database systems
- **Dry-run Mode**: A preview mode that shows what changes would be applied without executing them
- **Migration Runner**: The component responsible for executing migration files against the database
- **CLI**: Command-line interface for user interaction with the Migration Tool

## Requirements

### Requirement 1

**User Story:** As a developer, I want to initialize migration support in my project, so that I can start managing database schema changes

#### Acceptance Criteria

1. WHEN the developer executes the init command with a database connection string, THE Migration Tool SHALL create a migration tracking table in the target database
2. WHEN the developer executes the init command, THE Migration Tool SHALL create a migrations directory in the project root
3. IF the migration tracking table already exists, THEN THE Migration Tool SHALL display an informational message and exit without error
4. WHEN the init command completes successfully, THE Migration Tool SHALL display a confirmation message with the migrations directory path

### Requirement 2

**User Story:** As a developer, I want to create new migration files with a descriptive name, so that I can define schema changes in a structured way

#### Acceptance Criteria

1. WHEN the developer executes the new command with a migration name, THE Migration Tool SHALL generate a timestamped migration file with the format YYYYMMDD_HHMMSS_migration_name.sql
2. WHEN the Migration Tool generates a migration file, THE Migration Tool SHALL include template sections for up and down migrations with clear delimiters
3. WHEN the Migration Tool generates a migration file, THE Migration Tool SHALL place the file in the migrations directory
4. WHEN the migration file is created, THE Migration Tool SHALL display the file path to the developer

### Requirement 3

**User Story:** As a developer, I want to view the status of all migrations, so that I can see which migrations have been applied and which are pending

#### Acceptance Criteria

1. WHEN the developer executes the status command, THE Migration Tool SHALL query the migration tracking table for applied migrations
2. WHEN the developer executes the status command, THE Migration Tool SHALL scan the migrations directory for all migration files
3. WHEN the developer executes the status command, THE Migration Tool SHALL display a list showing each migration with its status as either applied or pending
4. WHEN the developer executes the status command, THE Migration Tool SHALL display the timestamp when each applied migration was executed

### Requirement 4

**User Story:** As a developer, I want to run all pending migrations, so that I can update my database schema to the latest version

#### Acceptance Criteria

1. WHEN the developer executes the up command, THE Migration Tool SHALL identify all pending migrations in chronological order
2. WHEN the Migration Tool executes a migration, THE Migration Tool SHALL wrap the migration statements in a database transaction
3. WHEN a migration executes successfully, THE Migration Tool SHALL record the migration in the migration tracking table with a timestamp
4. IF a migration fails during execution, THEN THE Migration Tool SHALL rollback the transaction and halt further migrations
5. WHEN all pending migrations complete, THE Migration Tool SHALL display a summary of applied migrations

### Requirement 5

**User Story:** As a developer, I want to rollback the last applied migration, so that I can undo schema changes when needed

#### Acceptance Criteria

1. WHEN the developer executes the down command, THE Migration Tool SHALL identify the most recently applied migration from the migration tracking table
2. WHEN the Migration Tool executes a rollback, THE Migration Tool SHALL execute the down section of the migration file within a transaction
3. WHEN a rollback executes successfully, THE Migration Tool SHALL remove the migration record from the migration tracking table
4. IF no migrations have been applied, THEN THE Migration Tool SHALL display an informational message and exit without error
5. IF the rollback fails during execution, THEN THE Migration Tool SHALL rollback the transaction and preserve the migration record

### Requirement 6

**User Story:** As a developer, I want to preview migration changes without applying them, so that I can verify the SQL statements before execution

#### Acceptance Criteria

1. WHEN the developer executes the up command with the dry-run flag, THE Migration Tool SHALL identify all pending migrations
2. WHEN the Migration Tool runs in dry-run mode, THE Migration Tool SHALL display the SQL statements that would be executed
3. WHEN the Migration Tool runs in dry-run mode, THE Migration Tool SHALL not execute any SQL statements against the database
4. WHEN the Migration Tool runs in dry-run mode, THE Migration Tool SHALL not modify the migration tracking table

### Requirement 7

**User Story:** As a developer, I want to use the migration tool with PostgreSQL, MySQL, or SQLite databases, so that I can manage schemas across different database systems

#### Acceptance Criteria

1. WHEN the developer provides a PostgreSQL connection string, THE Migration Tool SHALL connect using the PostgreSQL database adapter
2. WHEN the developer provides a MySQL connection string, THE Migration Tool SHALL connect using the MySQL database adapter
3. WHEN the developer provides a SQLite connection string, THE Migration Tool SHALL connect using the SQLite database adapter
4. WHEN the Database Adapter creates the migration tracking table, THE Database Adapter SHALL use SQL syntax compatible with the target database system
5. IF the connection string format is invalid or unsupported, THEN THE Migration Tool SHALL display an error message indicating the supported database types

### Requirement 8

**User Story:** As a developer, I want migrations to be protected from concurrent execution, so that multiple processes cannot corrupt the database state

#### Acceptance Criteria

1. WHEN the Migration Tool begins executing migrations, THE Migration Tool SHALL acquire an advisory lock on the migration tracking table
2. WHILE the Migration Tool holds the advisory lock, THE Migration Tool SHALL prevent other instances from executing migrations
3. WHEN the Migration Tool completes or fails migration execution, THE Migration Tool SHALL release the advisory lock
4. IF another instance holds the advisory lock, THEN THE Migration Tool SHALL display a message indicating migrations are in progress and exit

### Requirement 9

**User Story:** As a developer, I want to rollback to a specific migration version, so that I can undo multiple migrations at once

#### Acceptance Criteria

1. WHEN the developer executes the rollback command with a target version, THE Migration Tool SHALL identify all migrations applied after the target version
2. WHEN the Migration Tool executes the rollback, THE Migration Tool SHALL rollback migrations in reverse chronological order
3. WHEN each migration is rolled back, THE Migration Tool SHALL execute the down section within a transaction and remove the tracking record
4. IF the target version has not been applied, THEN THE Migration Tool SHALL display an error message and exit without changes
5. WHEN all rollbacks complete successfully, THE Migration Tool SHALL display a summary of rolled back migrations

### Requirement 10

**User Story:** As a developer, I want clear error messages when migrations fail, so that I can quickly identify and fix issues

#### Acceptance Criteria

1. WHEN a migration fails due to invalid SQL syntax, THE Migration Tool SHALL display the SQL error message and the line number where the error occurred
2. WHEN a migration fails, THE Migration Tool SHALL display the migration file name and timestamp
3. WHEN a database connection fails, THE Migration Tool SHALL display a descriptive error message indicating the connection issue
4. WHEN a migration file cannot be parsed, THE Migration Tool SHALL display an error message indicating the parsing issue and the file path
