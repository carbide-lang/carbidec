use clap::{Parser, Subcommand};

#[derive(Subcommand)]
pub enum CarbideCliCommand {}

#[derive(Parser)]
#[clap()]
pub struct CarbideCli {
    #[command(subcommand)]
    pub cmd: CarbideCliCommand,
}