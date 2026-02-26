use std::{fs::OpenOptions, sync::Arc};

use anyhow::Context;
use tokio::fs::File;
use tokio::sync::Mutex;

use crate::config::Config;

/// Shared application state.
///
/// This holds immutable configuration and a shared async file handle
/// for append-only logging.
#[derive(Debug)]
pub struct AppState {
    pub config: Config,
    pub log_file: Mutex<File>,
}

pub type SharedState = Arc<AppState>;

/// Initialize the shared application state.
///
/// Opens (or creates) the logfile in append-only mode and wraps it
/// alongside the configuration inside an `Arc`.
pub async fn init_state(config: Config) -> anyhow::Result<SharedState> {
    // Use std::fs::OpenOptions to ensure the file exists, then
    // convert it into a `tokio::fs::File` for async I/O.
    let std_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&config.logfile)
        .with_context(|| format!("failed to open logfile at {:?}", config.logfile))?;

    let file = File::from_std(std_file);

    Ok(Arc::new(AppState {
        config,
        log_file: Mutex::new(file),
    }))
}

