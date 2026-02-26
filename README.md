# Event Logger

High-performance HTTP event ingestion and JSON line logging service built with Rust and Axum.

This service exposes a minimal HTTP API for ingesting structured events and appending them to a file in JSON Lines format. It is designed to be simple, fast, and production-friendly.

## Features

- Async HTTP server powered by Axum  
- Structured JSON logging with `tracing`  
- Append-only JSON Lines file storage  
- Optional Bearer token authentication  
- Minimal allocations and low lock contention  
- Clean separation of config, handlers, state, and logging logic  

## Architecture

The application is structured into focused modules:

- `config.rs`  
  CLI parsing using `clap` and runtime configuration mapping.

- `main.rs`  
  Application bootstrap, tracing initialization, router setup, and server binding.

- `handlers.rs`  
  HTTP endpoint logic including authentication and request validation.

- `models.rs`  
  Request and response types with `serde` serialization.

- `state.rs`  
  Shared application state with async file handle protected by `Mutex`.

- `logger.rs`  
  Append-only JSON line writer with minimal locking.

Concurrency model:

- `SharedState` is `Arc<AppState>`  
- Log file wrapped in `tokio::sync::Mutex`  
- Mutex is held only during the write operation  
- OS buffering used for throughput optimization  

## Installation

**Requirements:**

- Rust 1.70+  
- Cargo  

Clone and build:

```bash
git clone <your-repo-url>
cd event-logger
cargo build --release
```

## Running the Service

**Basic usage:**

```bash
cargo run -- --logfile ./events.log
```

**With custom port:**

```bash
cargo run -- --logfile ./events.log --port 8080
```

**With authentication:**

```bash
cargo run -- --logfile ./events.log --token mysecrettoken
```

## API

### Health Check

`GET /health`

Response:

```json
{
  "status": "ok"
}
```

### Log Event

`POST /log`

**Headers:**

- `Content-Type: application/json`  
- `Authorization: Bearer <token>` (if enabled)  

**Body:**

```json
{
  "event": "user_login",
  "metadata": {
    "user_id": 123
  }
}
```

**Response:**

```json
{
  "status": "ok"
}
```

## Log Format

Each event is written as a single JSON line:

```json
{
  "timestamp": "2025-02-26T20:12:45.123Z",
  "event": "user_login",
  "metadata": { "user_id": 123 },
  "ip": "127.0.0.1",
  "user_agent": "curl/8.0"
}
```

The file is append-only and newline-delimited for easy ingestion into:

- `jq`  
- log processors  
- ELK stack  
- data pipelines  

## Configuration

CLI options:

- `--logfile <PATH>` (required)  
- `--port <PORT>` (default: `3000`)  
- `--token <TOKEN>` (optional)  

Logging level can be controlled with:

```bash
RUST_LOG=debug cargo run -- --logfile events.log
```

## Design Decisions

- No database to keep system lightweight  
- Append-only writes for durability and simplicity  
- No `sync_all` on each write to preserve throughput  
- JSON structured logs for observability  
- Explicit validation and authentication handling  

## Performance Considerations

- Async file writes via Tokio  
- Mutex scope minimized to write operations  
- OS-level buffering used intentionally  
- Stateless request handling  
- Suitable for moderate ingestion workloads  

## Future Improvements

- Log rotation  
- Rate limiting middleware  
- Graceful shutdown handling  
- Batching writes for higher throughput  
- Metrics endpoint  
- Integration tests  
- Structured error types instead of string status  

## Why This Project Exists

This project demonstrates:

- Real-world Rust async architecture  
- Clean modular design  
- Ownership-safe shared state  
- Practical HTTP service construction  
- Production-minded tradeoffs  

It is intentionally minimal but extensible.

