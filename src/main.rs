mod cli;
mod core;
mod adapters;
mod parser;
mod errors;

use clap::Parser;
use cli::{Cli, Commands};
use colored::*;
use std::path::PathBuf;
use adapters::DatabaseAdapter;
use core::{MigrationGenerator, MigrationRunner};
use parser::MigrationParser;

const MIGRATIONS_DIR: &str = "migrations";

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Init { database_url } => {
            handle_init(database_url).await
        }
        Commands::New { name } => {
            handle_new(name).await
        }
        Commands::Status => {
            handle_status().await
        }
        Commands::Up { dry_run } => {
            handle_up(dry_run).await
        }
        Commands::Down => {
            handle_down().await
        }
        Commands::Rollback { to } => {
            handle_rollback(to).await
        }
    };

    if let Err(e) = result {
        eprintln!("{}", format!("Error: {}", e).red());
        std::process::exit(1);
    }
}

fn parse_database_url(url: &str) -> anyhow::Result<&str> {
    if url.starts_with("postgres://") || url.starts_with("postgresql://") {
        Ok("postgres")
    } else if url.starts_with("cockroachdb://") || url.contains(":26257") {
        Ok("cockroachdb")
    } else if url.starts_with("mysql://") {
        Ok("mysql")
    } else if url.starts_with("sqlite://") {
        Ok("sqlite")
    } else if url.starts_with("mongodb://") || url.starts_with("mongodb+srv://") {
        Ok("mongodb")
    } else if url.starts_with("cassandra://") {
        Ok("cassandra")
    } else {
        Err(anyhow::anyhow!(
            "Unsupported database URL. Supported schemes: postgres://, mysql://, sqlite://, mongodb://, cassandra://, cockroachdb://"
        ))
    }
}

async fn create_adapter(database_url: &str) -> anyhow::Result<Box<dyn DatabaseAdapter>> {
    let db_type = parse_database_url(database_url)?;

    match db_type {
        "postgres" => {
            let adapter = adapters::postgres::PostgresAdapter::connect(database_url).await?;
            Ok(Box::new(adapter))
        }
        "cockroachdb" => {
            let adapter = adapters::cockroachdb::CockroachDbAdapter::connect(database_url).await?;
            Ok(Box::new(adapter))
        }
        "mysql" => {
            let adapter = adapters::mysql::MySqlAdapter::connect(database_url).await?;
            Ok(Box::new(adapter))
        }
        "sqlite" => {
            let adapter = adapters::sqlite::SqliteAdapter::connect(database_url).await?;
            Ok(Box::new(adapter))
        }
        "mongodb" => {
            let adapter = adapters::mongodb::MongoDbAdapter::connect(database_url).await?;
            Ok(Box::new(adapter))
        }
        "cassandra" => {
            let adapter = adapters::cassandra::CassandraAdapter::connect(database_url).await?;
            Ok(Box::new(adapter))
        }
        _ => Err(anyhow::anyhow!("Unsupported database type")),
    }
}

async fn handle_init(database_url: String) -> anyhow::Result<()> {
    let adapter = create_adapter(&database_url).await?;
    adapter.create_migration_table().await?;

    let migrations_dir = PathBuf::from(MIGRATIONS_DIR);
    if !migrations_dir.exists() {
        std::fs::create_dir_all(&migrations_dir)?;
    }

    println!(
        "{}",
        format!("✓ Initialized migrations in {}", migrations_dir.display()).green()
    );
    Ok(())
}

async fn handle_new(name: String) -> anyhow::Result<()> {
    let migrations_dir = PathBuf::from(MIGRATIONS_DIR);
    let generator = MigrationGenerator::new(migrations_dir);
    let filepath = generator.create(&name)?;

    println!(
        "{}",
        format!("✓ Created migration: {}", filepath.display()).green()
    );
    Ok(())
}

async fn handle_status() -> anyhow::Result<()> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| anyhow::anyhow!("DATABASE_URL environment variable not set"))?;

    let adapter = create_adapter(&database_url).await?;
    let migrations_dir = PathBuf::from(MIGRATIONS_DIR);
    let parser = MigrationParser::new(migrations_dir);

    let applied = adapter.get_applied_migrations().await?;
    let all_migrations = parser.scan_directory()?;
    let total_migrations = all_migrations.len();

    println!("\n{}", "Migration Status:".bold());
    println!("{}", "─".repeat(80));

    for migration_file in &all_migrations {
        let is_applied = applied.iter().any(|m| m.version == migration_file.version);
        let migration = parser.parse_file(&migration_file.path)?;

        if is_applied {
            let record = applied.iter().find(|m| m.version == migration_file.version).unwrap();
            println!(
                "{} {} - {} (applied at {})",
                "✓".green(),
                migration.version,
                migration.name,
                record.applied_at.format("%Y-%m-%d %H:%M:%S")
            );
        } else {
            println!(
                "{} {} - {}",
                "○".yellow(),
                migration.version,
                migration.name.yellow()
            );
        }
    }

    println!("{}", "─".repeat(80));
    println!(
        "Applied: {} | Pending: {}",
        applied.len().to_string().green(),
        (total_migrations - applied.len()).to_string().yellow()
    );
    println!();

    Ok(())
}

async fn handle_up(dry_run: bool) -> anyhow::Result<()> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| anyhow::anyhow!("DATABASE_URL environment variable not set"))?;

    let adapter = create_adapter(&database_url).await?;
    let migrations_dir = PathBuf::from(MIGRATIONS_DIR);
    let runner = MigrationRunner::new(adapter.as_ref(), migrations_dir);

    if dry_run {
        println!("{}", "Running in dry-run mode...".cyan());
    }

    let applied = runner.run_pending(dry_run).await?;

    if applied.is_empty() {
        println!("{}", "No pending migrations".yellow());
    } else if dry_run {
        println!("\n{}", format!("Would apply {} migration(s)", applied.len()).cyan());
    } else {
        println!(
            "{}",
            format!("✓ Applied {} migration(s)", applied.len()).green()
        );
        for version in applied {
            println!("  - {}", version);
        }
    }

    Ok(())
}

async fn handle_down() -> anyhow::Result<()> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| anyhow::anyhow!("DATABASE_URL environment variable not set"))?;

    let adapter = create_adapter(&database_url).await?;
    let migrations_dir = PathBuf::from(MIGRATIONS_DIR);
    let runner = MigrationRunner::new(adapter.as_ref(), migrations_dir);

    let version = runner.rollback_last().await?;

    println!(
        "{}",
        format!("✓ Rolled back migration: {}", version).green()
    );

    Ok(())
}

async fn handle_rollback(to: String) -> anyhow::Result<()> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| anyhow::anyhow!("DATABASE_URL environment variable not set"))?;

    let adapter = create_adapter(&database_url).await?;
    let migrations_dir = PathBuf::from(MIGRATIONS_DIR);
    let runner = MigrationRunner::new(adapter.as_ref(), migrations_dir);

    let rolled_back = runner.rollback_to(&to).await?;

    if rolled_back.is_empty() {
        println!("{}", "No migrations to rollback".yellow());
    } else {
        println!(
            "{}",
            format!("✓ Rolled back {} migration(s)", rolled_back.len()).green()
        );
        for version in rolled_back {
            println!("  - {}", version);
        }
    }

    Ok(())
}
