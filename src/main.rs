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
    Set {
        number: u64,
    },
    Thp {
        #[command(subcommand)]
        command: ThpCommands,
    },
}

#[derive(Subcommand)]
enum ThpCommands {
    Get,
    Set { mode: hpages::ThpMode },
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    karen::escalate_if_needed()?;

    match &cli.command {
        Commands::Info => {
            frontend::print_single_hugepage_size();
        }
        Commands::Set { number } => {
            hpages::set_hugepages(*number)?;
        }
        Commands::Thp { command } => match command {
            ThpCommands::Get => {
                let mode = hpages::get_thp_mode(hpages::get_hugepage_size()?)?;
                println!("{}", mode);
            }
            ThpCommands::Set { mode } => {
                hpages::set_thp_mode(hpages::get_hugepage_size()?, mode)?;
            }
        },
    }

    Ok(())
}
