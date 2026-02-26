use std::path::PathBuf;

use clap::Parser;


///
/// This uses `clap`'s derive API to provide a clean, declarative
/// command-line interface for the binary.
#[derive(Debug, Parser)]
#[command(
    name = "event-logger",
    version,
    about = "High-performance HTTP event ingestion and logging service"
)]
pub struct CliConfig {
    /// Path to the logfile to append JSON events to.
    #[arg(long = "logfile")]
    pub logfile: PathBuf,

    /// Optional bearer token that clients must present for authentication.
    #[arg(long = "token")]
    pub token: Option<String>,

    /// Port for the HTTP server to bind to.
    #[arg(long = "port", default_value_t = 3000)]
    pub port: u16,
}

/// Runtime configuration derived from CLI options.
///
/// This is the configuration stored in application state and
/// shared across handlers.
#[derive(Debug)]
pub struct Config {
    pub logfile: PathBuf,
    pub token: Option<String>,
    pub port: u16,
}

impl From<CliConfig> for Config {
    fn from(cli: CliConfig) -> Self {
        Self {
            logfile: cli.logfile,
            token: cli.token,
            port: cli.port,
        }
    }
}

