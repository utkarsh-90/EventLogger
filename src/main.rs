mod config;
mod handlers;
mod logger;
mod models;
mod state;

use std::net::SocketAddr;

use anyhow::Context;
use axum::{
    routing::{get, post},
    Router,
};
use clap::Parser;
use config::{CliConfig, Config};
use handlers::{health, log_event};
use state::{init_state, SharedState};
use tokio::net::TcpListener;
use tracing::{info, Level};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing()?;

    let cli = CliConfig::parse();
    let config = Config::from(cli);

    info!(
        logfile = ?config.logfile,
        port = config.port,
        has_token = config.token.is_some(),
        "starting event-logger service"
    );

    let state: SharedState = init_state(config).await?;
    let port = state.config.port;

    let app = build_router(state.clone());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    let listener = TcpListener::bind(addr)
        .await
        .with_context(|| format!("failed to bind to {}", addr))?;

    info!(%addr, "listening for HTTP traffic");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .context("HTTP server error")?;

    Ok(())
}

fn build_router(state: SharedState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/log", post(log_event))
        .with_state(state)
}

fn init_tracing() -> anyhow::Result<()> {
    // Use JSON-structured logs by default, with level controlled by RUST_LOG.
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::default().add_directive(Level::INFO.into())
    });

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .json()
        .with_current_span(false)
        .with_span_list(false)
        .with_target(false)
        .init();

    Ok(())
}

