// CLI module for command-line interface handling

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "migrator")]
#[command(about = "Database migration tool for PostgreSQL, MySQL, and SQLite", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize migration support in the database
    Init {
        /// Database connection URL (e.g., postgres://user:pass@localhost/db)
        database_url: String,
    },
    /// Create a new migration file
    New {
        /// Name of the migration
        name: String,
    },
    /// Show the status of all migrations
    Status,
    /// Run all pending migrations
    Up {
        /// Preview changes without executing them
        #[arg(long)]
        dry_run: bool,
    },
    /// Rollback the last applied migration
    Down,
    /// Rollback to a specific migration version
    Rollback {
        /// Target migration version to rollback to
        #[arg(long)]
        to: String,
    },
}
