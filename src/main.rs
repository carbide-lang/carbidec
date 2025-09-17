use clap::Parser;

use crate::cli::CarbideCli;

mod cli;

fn main() -> Result<(), String> {
    let cli = CarbideCli::parse();
    
    Ok(())
}