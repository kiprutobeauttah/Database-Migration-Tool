// Errors module for custom error types

use thiserror::Error;

/// Custom error types for the migration tool
#[derive(Error, Debug)]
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

/// Result type alias for convenience
pub type Result<T> = anyhow::Result<T>;
