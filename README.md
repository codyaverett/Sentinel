# Sentinel - Self-Hosted Error Tracking

A lightweight, self-hosted alternative to Sentry built with Rust, SQLite, and HTMX.

## 🎯 Goals

- **Simple**: Single binary deployment, SQLite by default
- **Compatible**: Works with existing Sentry SDKs
- **Fast**: Written in Rust for maximum performance
- **Minimal**: No complex infrastructure (Kafka, Redis, etc.)
- **Self-Hosted**: Full control over your error data

## 🏗️ Architecture

```
Your App (Sentry SDK) → Sentinel API → SQLite
                              ↓
                         HTMX Dashboard
```

**Core Components**:
- **Ingestion API**: Axum-based HTTP server (Sentry-compatible)
- **Event Processing**: Tokio async workers
- **Storage**: SQLite (with SeaORM for DB abstraction)
- **Web UI**: Server-rendered HTMX interface

## 🚀 Quick Start

### Prerequisites

- Rust 1.75+ ([rustup.rs](https://rustup.rs))
- SQLite 3.x (usually pre-installed)

### Installation

```bash
# Clone the repository
git clone https://github.com/your-org/sentinel.git
cd sentinel

# Build the project
cargo build --release

# Run the server
./target/release/sentinel

# Or run in development mode
cargo run
```

### Configuration

Create a `sentinel.toml` file:

```toml
[server]
host = "0.0.0.0"
port = 8080

[database]
url = "sqlite://./sentinel.db"
max_connections = 5

[processing]
worker_count = 4
queue_size = 10000

[retention]
event_retention_days = 90
resolved_issue_retention_days = 30

[security]
secret_key = "your-secret-key-here"
allowed_origins = ["*"]
```

Or use environment variables:

```bash
export SENTINEL__DATABASE__URL="sqlite://./data/sentinel.db"
export SENTINEL__SECURITY__SECRET_KEY="your-secret-key"
export SENTINEL__SERVER__PORT=8080
```

## 📦 Using with Sentry SDKs

Sentinel is compatible with official Sentry SDKs!

### JavaScript/TypeScript

```javascript
import * as Sentry from "@sentry/browser";

Sentry.init({
  dsn: "http://public_key@localhost:8080/1",
  environment: "production",
  release: "my-app@1.0.0",
});

// Use normally
throw new Error("Test error");
```

### Python

```python
import sentry_sdk

sentry_sdk.init(
    dsn="http://public_key@localhost:8080/1",
    environment="production",
    release="my-app@1.0.0",
)

# Use normally
raise Exception("Test error")
```

### Rust

```rust
use sentry;

sentry::init((
    "http://public_key@localhost:8080/1",
    sentry::ClientOptions {
        release: Some("my-app@1.0.0".into()),
        environment: Some("production".into()),
        ..Default::default()
    },
));

// Use normally
panic!("Test error");
```

## 🏃 Development

### Project Structure

```
sentinel/
├── src/
│   ├── main.rs              # Application entry point
│   ├── config.rs            # Configuration
│   ├── api/                 # HTTP endpoints
│   │   ├── ingestion.rs     # Event ingestion
│   │   ├── dashboard.rs     # Web UI
│   │   ├── projects.rs      # Project API
│   │   └── issues.rs        # Issue API
│   ├── models/              # Database models
│   ├── processing/          # Event processing
│   ├── database/            # Database layer
│   ├── types/               # Shared types
│   │   └── events.rs        # Event schemas
│   └── templates/           # HTMX templates
├── migrations/              # Database migrations
├── static/                  # Static assets
└── tests/                   # Tests
```

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests
cargo test --test integration

# With logging
RUST_LOG=debug cargo test
```

### Database Migrations

The application automatically runs migrations on startup. To create a new migration:

```bash
# Using SeaORM CLI
cargo install sea-orm-cli
sea-orm-cli migrate generate create_new_table
```

## 🐳 Docker Deployment

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y \
    libsqlite3-0 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/sentinel /usr/local/bin/
EXPOSE 8080
CMD ["sentinel"]
```

```bash
# Build image
docker build -t sentinel:latest .

# Run container
docker run -d \
  -p 8080:8080 \
  -v $(pwd)/data:/data \
  -e SENTINEL__DATABASE__URL="sqlite:///data/sentinel.db" \
  -e SENTINEL__SECURITY__SECRET_KEY="your-secret" \
  sentinel:latest
```

## 🔧 API Endpoints

### Ingestion

```
POST /api/0/envelope/           - Main ingestion (envelope format)
POST /api/:project_id/store/    - Legacy store endpoint
```

### Web UI (HTMX)

```
GET  /                          - Dashboard
GET  /projects/:slug            - Project detail
GET  /issues/:id                - Issue detail
POST /issues/:id/resolve        - Mark resolved
POST /issues/:id/ignore         - Mark ignored
```

### REST API

```
GET  /api/projects/:id/stats    - Project statistics
GET  /api/issues/:id/events     - Issue events (paginated)
```

## 📊 Features

### ✅ Current (MVP)

- [x] Event ingestion (Sentry SDK compatible)
- [x] Issue grouping by fingerprint
- [x] SQLite storage
- [x] Basic web dashboard (HTMX)
- [x] Project management
- [x] Event viewing
- [x] Stack trace display

### 🚧 Planned

- [ ] User authentication
- [ ] Search & filtering
- [ ] Alert rules
- [ ] Email notifications
- [ ] Source maps support
- [ ] Performance monitoring
- [ ] PostgreSQL support
- [ ] Multi-tenant organizations

## 🔐 Security

### DSN Format

```
http://PUBLIC_KEY@HOST:PORT/PROJECT_ID
```

- `PUBLIC_KEY`: For SDK authentication (in client code)
- `SECRET_KEY`: For API access (server-side only)
- `PROJECT_ID`: Numeric project identifier

### Rate Limiting

Sentinel includes per-project rate limiting to prevent abuse:

```toml
[rate_limiting]
events_per_second = 100
burst_size = 1000
```

## 📈 Performance

**Targets (single instance)**:
- Ingestion: < 50ms p95
- Processing: < 500ms p95
- Throughput: 1000 events/second
- Dashboard: < 200ms p95

**Benchmarks** (on modest hardware):
```
TODO: Add benchmarks
```

## 🗄️ Database

### SQLite (Default)

Perfect for small to medium deployments:
- Up to 1M events/day
- < 10GB database size
- Single server deployments

### PostgreSQL Migration

When you outgrow SQLite, migrate to PostgreSQL:

```bash
# 1. Export data (custom script needed)
./scripts/export-sqlite.sh

# 2. Change connection string
SENTINEL__DATABASE__URL="postgres://user:pass@localhost/sentinel"

# 3. Import data
./scripts/import-postgres.sh
```

## 🤝 Contributing

Contributions welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md).

### Development Setup

```bash
# Clone and build
git clone https://github.com/your-org/sentinel.git
cd sentinel
cargo build

# Run with hot reload
cargo watch -x run

# Format code
cargo fmt

# Run linter
cargo clippy
```

## 📝 License

MIT License - see [LICENSE](LICENSE)

## 🙏 Credits

Inspired by [Sentry](https://github.com/getsentry/sentry) - this project aims to provide a lightweight, self-hosted alternative while maintaining SDK compatibility.

## 📧 Support

- GitHub Issues: [Report bugs](https://github.com/your-org/sentinel/issues)
- Discussions: [Ask questions](https://github.com/your-org/sentinel/discussions)

---

**Status**: 🚧 Early Development - Not production ready yet!

Current version: 0.1.0-alpha
