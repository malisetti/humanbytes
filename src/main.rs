#![forbid(unsafe_code)]

use anyhow::Result;
use clap::{Parser, Subcommand};
use humanbytes::{format, parse};
use std::process::ExitCode;

#[derive(Parser, Debug)]
#[command(
    name = "humanbytes",
    version,
    about = "Format bytes to human-readable strings and parse them back"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Raw byte count to format (when not using the parse subcommand)
    #[arg(value_name = "BYTES")]
    bytes: Option<u64>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Parse a human-readable byte string to a raw byte count
    Parse {
        /// Value such as "1.0 MB"
        value: String,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Some(Commands::Parse { value }) => {
            println!("{}", parse(&value)?);
        }
        None => {
            let n = cli
                .bytes
                .ok_or_else(|| anyhow::anyhow!("missing byte count argument"))?;
            println!("{}", format(n));
        }
    }
    Ok(())
}
