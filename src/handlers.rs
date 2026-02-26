use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use tracing::{error, info, warn};

use crate::logger::append_log_entry;
use crate::models::{LogEntry, LogRequest, StatusResponse};
use crate::state::SharedState;

/// Health check endpoint.
pub async fn health() -> impl IntoResponse {
    let body = Json(StatusResponse {
        status: "ok".to_string(),
    });
    (StatusCode::OK, body)
}

/// Log ingestion endpoint.
pub async fn log_event(
    State(state): State<SharedState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(payload): Json<LogRequest>,
) -> impl IntoResponse {
    // Optional token-based authentication.
    if let Some(expected_token) = state.config.token.as_ref() {
        match headers.get(axum::http::header::AUTHORIZATION) {
            Some(value) => {
                let value = match value.to_str() {
                    Ok(v) => v,
                    Err(_) => {
                        warn!("authorization header is not valid UTF-8");
                        return (
                            StatusCode::UNAUTHORIZED,
                            Json(StatusResponse {
                                status: "unauthorized".to_string(),
                            }),
                        );
                    }
                };
                let expected_header = format!("Bearer {}", expected_token);
                if value != expected_header {
                    warn!("authorization token mismatch");
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(StatusResponse {
                            status: "unauthorized".to_string(),
                        }),
                    );
                }
            }
            None => {
                warn!("authorization header missing");
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(StatusResponse {
                        status: "unauthorized".to_string(),
                    }),
                );
            }
        }
    }

    // Basic validation.
    if payload.event.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(StatusResponse {
                status: "event must not be empty".to_string(),
            }),
        );
    }

    let ip = addr.ip().to_string();

    let user_agent = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let entry = LogEntry {
        timestamp: Utc::now(),
        event: payload.event,
        metadata: payload.metadata,
        ip,
        user_agent,
    };

    info!("received event");

    if let Err(err) = append_log_entry(&state, &entry).await {
        error!(%err, "failed to append log entry");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(StatusResponse {
                status: "failed to persist event".to_string(),
            }),
        );
    }

    (
        StatusCode::OK,
        Json(StatusResponse {
            status: "ok".to_string(),
        }),
    )
}

