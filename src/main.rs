mod cli;
mod core;
mod adapters;
mod parser;
mod errors;

use clap::Parser;
use cli::{Cli, Commands};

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
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

async fn handle_init(database_url: String) -> anyhow::Result<()> {
    // TODO: Implement init command handler
    println!("Init command called with database_url: {}", database_url);
    Ok(())
}

async fn handle_new(name: String) -> anyhow::Result<()> {
    // TODO: Implement new command handler
    println!("New command called with name: {}", name);
    Ok(())
}

async fn handle_status() -> anyhow::Result<()> {
    // TODO: Implement status command handler
    println!("Status command called");
    Ok(())
}

async fn handle_up(dry_run: bool) -> anyhow::Result<()> {
    // TODO: Implement up command handler
    println!("Up command called with dry_run: {}", dry_run);
    Ok(())
}

async fn handle_down() -> anyhow::Result<()> {
    // TODO: Implement down command handler
    println!("Down command called");
    Ok(())
}

async fn handle_rollback(to: String) -> anyhow::Result<()> {
    // TODO: Implement rollback command handler
    println!("Rollback command called with to: {}", to);
    Ok(())
}
