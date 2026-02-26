use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Incoming JSON payload for the `/log` endpoint.
#[derive(Debug, Deserialize)]
pub struct LogRequest {
    pub event: String,
    #[serde(default)]
    pub metadata: Value,
}

/// Structured log entry written to the logfile as a single JSON line.
#[derive(Debug, Serialize)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub event: String,
    pub metadata: Value,
    pub ip: String,
    pub user_agent: String,
}

/// Simple JSON response type for success / health endpoints.
#[derive(Debug, Serialize)]
pub struct StatusResponse {
    pub status: String,
}

