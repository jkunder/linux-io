// config.rs defines the CLI for the linux-io tool using clap v4.
use clap::{Parser, ValueEnum};
use tracing::Level;

#[derive(Debug, Parser)]
#[command(name = "linux-io")]
#[command(version = "0.1.0")]
#[command(author = "Jonathan Kunder <jon@kunder.cc>")]
#[command(about = "CLI tool to observe network interfaces via AF_PACKET")]
pub struct Cli {
    /// Network interface to bind with AF_PACKET.
    #[arg(short, long, value_name = "INTERFACE")]
    pub interface: String,

    /// Logging verbosity level.
    #[arg(short, long, value_enum, default_value = "info")]
    pub verbosity: Verbosity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Verbosity {
    Debug,
    Info,
    Warn,
    Error,
}

impl From<Verbosity> for Level {
    fn from(verbosity: Verbosity) -> Self {
        match verbosity {
            Verbosity::Debug => Level::DEBUG,
            Verbosity::Info => Level::INFO,
            Verbosity::Warn => Level::WARN,
            Verbosity::Error => Level::ERROR,
        }
    }
}