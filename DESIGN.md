# DESIGN

## 1. System Goals

**Primary goals:**

- Provide a minimal, high-performance HTTP event ingestion service  
- Persist events durably in append-only JSON Lines format  
- Maintain low operational complexity  
- Keep architecture simple and maintainable  
- Avoid external dependencies such as databases  

**Secondary goals:**

- Demonstrate clean async Rust architecture  
- Use structured logging and observability practices  
- Maintain explicit ownership and state management  
- Keep extension paths clear  

This system is intentionally minimal but designed to scale conceptually.

## 2. Functional Requirements

**Expose HTTP API**

- `GET /health`  
- `POST /log`  

**Accept JSON payload with:**

- `event` string  
- optional `metadata` object  

**Enrich event with:**

- timestamp  
- client IP  
- user agent  

**Persist:**

- Append event as one JSON line to a file  
- Optional Bearer token authentication  

## 3. Non-Functional Requirements

- Low latency request handling  
- Minimal memory overhead  
- Safe concurrency  
- Clear error propagation  
- Predictable file write behavior  

## 4. Architecture Overview

The system is structured into clearly separated modules:

- `main.rs`  
  Application bootstrap, tracing initialization, router configuration.

- `config.rs`  
  CLI configuration parsing and runtime configuration mapping.

- `handlers.rs`  
  HTTP request validation, authentication, and response construction.

- `state.rs`  
  Shared application state including async file handle.

- `logger.rs`  
  Append-only write logic.

- `models.rs`  
  Request and response data structures.

**Concurrency model:**

- `SharedState = Arc<AppState>`  
- `log_file = tokio::sync::Mutex<File>`  
- Mutex held only during write operations  
- No blocking operations inside async context  

## 5. Data Flow

1. Client sends `POST /log`  
2. Handler validates authentication  
3. Handler validates payload  
4. Metadata enriched with:  
   - UTC timestamp  
   - client IP  
   - user agent  
5. Entry serialized to JSON  
6. Serialized line appended to file  
7. Success or error returned  

## 6. Concurrency Model

- Each request is handled asynchronously via Tokio runtime  
- Shared file handle is protected by async `Mutex`  
- Lock is acquired only during write  
- OS buffering is relied upon for throughput  

This prevents:

- Data races  
- Interleaved writes  
- File corruption  

Tradeoff:

- Single mutex means serialized writes  
- Throughput limited by file I/O  

For moderate workloads, this is acceptable.

## 7. Tradeoffs

### Simplicity vs Throughput

**Decision:**  
Use single shared file + mutex.

**Reason:**

- Simpler mental model  
- Avoid batching complexity  
- Avoid background workers  

**Alternative:**

- Channel-based batching writer  
- Dedicated writer task  

Not chosen for initial implementation.

### Durability vs Performance

**Decision:**  
Do not call `sync_all` on every write.

**Reason:**

- `sync_all` significantly reduces throughput  
- OS buffering is acceptable for many logging workloads  

**Tradeoff:**

- Risk of data loss on sudden crash  

**Future improvement:**

- Configurable flush strategy  

### No Database

**Decision:**  
File-based append-only storage.

**Reason:**

- Minimal dependencies  
- Zero external infrastructure  
- Easy to pipe into analytics systems  

**Tradeoff:**

- No querying capability  
- No indexing  

## 8. Failure Handling

- **Invalid JSON**  
  - Axum rejects request before handler executes  
  - Returns 400 automatically  

- **Missing or Invalid Token**  
  - Returns 401 Unauthorized  
  - Logged with `warn` level  

- **Empty Event**  
  - Returns 400 Bad Request  

- **File Write Failure**  
  - Returns 500 Internal Server Error  
  - Error logged with structured tracing  

## 9. Security Considerations

- Optional Bearer token authentication  
- No TLS termination inside service  
- Intended to run behind reverse proxy in production  

**Future improvements:**

- Rate limiting  
- IP allowlist  
- Request size limits  
- Structured audit logging  

## 10. Observability

- Structured JSON logs via `tracing`  
- Log level controlled by `RUST_LOG`  
- Includes contextual error information  

**Future:**

- Prometheus metrics  
- Request latency histograms  
- Structured request IDs  

## 11. Scalability Characteristics

Current scaling model:

- Single process  
- Single append-only file  

Scaling options:

- Horizontal scaling behind load balancer  
- Separate log files per instance  
- Ship logs to centralized aggregator  

Limitations:

- Write contention grows with QPS  
- No batching layer  

## 12. Future Improvements

High-impact improvements:

- Dedicated async writer task with channel  
- Graceful shutdown with drain  
- Log rotation  
- Backpressure handling  
- Integration tests  
- Structured error types instead of string status  
- Middleware for request ID injection  
- Metrics endpoint  

## 13. Why This Design Matters

This project demonstrates:

- Explicit ownership and shared state management  
- Clean separation of concerns  
- Safe concurrency in async Rust  
- Real-world backend tradeoff reasoning  

It prioritizes clarity, correctness, and maintainability over premature optimization.

