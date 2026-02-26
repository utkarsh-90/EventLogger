use anyhow::Context;
use tokio::io::AsyncWriteExt;

use crate::models::LogEntry;
use crate::state::SharedState;

/// Append a single JSON log entry as a line to the configured logfile.
///
/// This function performs minimal allocation and holds the mutex only
/// for the duration of the write to keep contention low.
pub async fn append_log_entry(state: &SharedState, entry: &LogEntry) -> anyhow::Result<()> {
    let line = serde_json::to_string(entry).context("failed to serialize log entry to JSON")?;

    let mut file_guard = state
        .log_file
        .lock()
        .await;

    file_guard
        .write_all(line.as_bytes())
        .await
        .context("failed to write log entry")?;

    file_guard
        .write_all(b"\n")
        .await
        .context("failed to write log entry newline")?;

    // Rely on OS buffering; we intentionally do not call `sync_all`
    // on every request for throughput reasons.

    Ok(())
}

