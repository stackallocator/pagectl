use clap::{Parser, Subcommand};

use std::error::Error;

pub mod frontend;
pub mod hpages;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Info,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    karen::escalate_if_needed()?;

    match &cli.command {
        Commands::Info => frontend::print_single_hugepage_size(),
    }

    Ok(())
}
