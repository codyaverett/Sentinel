# Sentinel - Self-Hosted Error Tracking System

## Architecture Overview

A lightweight, self-hosted alternative to Sentry built with:
- **Rust** for the core API and ingestion
- **SQLite** (with database abstraction) for storage
- **HTMX** for the minimal frontend
- **In-memory channels** for async processing (no Kafka dependency)

## Core Principles

1. **Simplicity First**: Start with SQLite, single binary deployment
2. **Database Agnostic**: Abstract database layer for future PostgreSQL/MySQL support
3. **Minimal Dependencies**: Avoid heavy infrastructure (Kafka, ClickHouse, etc.)
4. **Progressive Enhancement**: Add complexity only when needed
5. **Self-Contained**: Single binary with embedded frontend

---

## System Components

### 1. Event Ingestion Service (Relay Equivalent)
**Technology**: Rust (Axum web framework)

**Responsibilities**:
- Accept SDK events via HTTP POST (`/api/0/envelope/`)
- Validate DSN (Data Source Name) and project ID
- Rate limiting per project
- Basic event normalization
- Enqueue events for async processing
- Return 200 OK quickly to SDK

**Key Endpoints**:
```
POST /api/0/envelope/           - Main ingestion endpoint
POST /api/0/store/              - Legacy store endpoint
GET  /api/0/projects/{id}/keys/ - Get project config
```

### 2. Event Processing Pipeline
**Technology**: Rust async workers (Tokio)

**Flow**:
```
SDK → HTTP Handler → Validation → Channel Queue → Worker Pool → Database
```

**Processing Steps**:
1. **Parse & Validate**: Extract event type, validate schema
2. **Enrich**: Add timestamps, server context, geo-location (optional)
3. **Fingerprint**: Generate issue fingerprint for grouping
4. **Store**: Save to database
5. **Notify**: Check alert rules (future)

### 3. Data Storage Layer
**Technology**: SQLite with SeaORM (abstraction layer)

**Database Schema**:

#### Projects Table
```sql
CREATE TABLE projects (
    id INTEGER PRIMARY KEY,
    organization_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    slug TEXT UNIQUE NOT NULL,
    platform TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (organization_id) REFERENCES organizations(id)
);
```

#### DSN Keys Table
```sql
CREATE TABLE project_keys (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL,
    public_key TEXT UNIQUE NOT NULL,
    secret_key TEXT,
    is_active BOOLEAN DEFAULT 1,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id)
);
```

#### Events Table
```sql
CREATE TABLE events (
    id INTEGER PRIMARY KEY,
    event_id TEXT UNIQUE NOT NULL,
    project_id INTEGER NOT NULL,
    platform TEXT,
    message TEXT,
    level TEXT, -- error, warning, info, debug
    timestamp TIMESTAMP NOT NULL,
    fingerprint TEXT NOT NULL, -- for grouping
    tags JSON,
    contexts JSON,
    exception JSON,
    stacktrace JSON,
    breadcrumbs JSON,
    user_context JSON,
    environment TEXT,
    release TEXT,
    server_name TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id)
);

CREATE INDEX idx_events_project_timestamp ON events(project_id, timestamp DESC);
CREATE INDEX idx_events_fingerprint ON events(fingerprint);
CREATE INDEX idx_events_level ON events(level);
```

#### Issues Table (Grouped Events)
```sql
CREATE TABLE issues (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL,
    fingerprint TEXT UNIQUE NOT NULL,
    first_seen TIMESTAMP NOT NULL,
    last_seen TIMESTAMP NOT NULL,
    event_count INTEGER DEFAULT 1,
    status TEXT DEFAULT 'unresolved', -- unresolved, resolved, ignored
    level TEXT,
    title TEXT,
    culprit TEXT,
    FOREIGN KEY (project_id) REFERENCES projects(id)
);

CREATE INDEX idx_issues_project_status ON issues(project_id, status);
CREATE INDEX idx_issues_last_seen ON issues(last_seen DESC);
```

#### Organizations Table
```sql
CREATE TABLE organizations (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    slug TEXT UNIQUE NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

#### Users Table (Basic Auth)
```sql
CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    name TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### 4. Web API & Frontend
**Technology**: Rust (Axum) + HTMX

**Architecture**: Server-Side Rendering with HTMX for interactivity

**Key Routes**:
```
GET  /                           - Dashboard (HTMX)
GET  /organizations/{slug}/      - Org overview
GET  /projects/{slug}/           - Project dashboard
GET  /projects/{slug}/issues/    - Issue list (HTMX partial)
GET  /issues/{id}/               - Issue detail page
POST /issues/{id}/resolve        - HTMX action
POST /issues/{id}/ignore         - HTMX action

# API Routes
GET  /api/projects/{id}/stats/   - JSON stats
GET  /api/issues/{id}/events/    - Paginated events
```

**HTMX Patterns**:
```html
<!-- Issue List with auto-refresh -->
<div hx-get="/projects/my-app/issues/" 
     hx-trigger="every 5s"
     hx-swap="innerHTML">
  <!-- Issue rows rendered server-side -->
</div>

<!-- Mark as resolved button -->
<button hx-post="/issues/123/resolve" 
        hx-swap="outerHTML">
  Resolve
</button>
```

### 5. Background Workers
**Technology**: Tokio tasks

**Jobs**:
1. **Issue Aggregator**: Group events by fingerprint
2. **Stats Calculator**: Compute project statistics
3. **Cleanup**: Archive old events (retention policy)
4. **Symbolication** (future): Process stack traces

---

## Event Flow Diagram

```
┌─────────────┐
│   Your App  │
│   (SDK)     │
└──────┬──────┘
       │ HTTP POST /api/0/envelope/
       ▼
┌─────────────────────────────┐
│  Axum HTTP Handler          │
│  - Validate DSN             │
│  - Extract event_id         │
│  - Return 200 OK quickly    │
└──────┬──────────────────────┘
       │ Send to channel
       ▼
┌─────────────────────────────┐
│  In-Memory Queue            │
│  (tokio::sync::mpsc)        │
└──────┬──────────────────────┘
       │
       ▼
┌─────────────────────────────┐
│  Worker Pool (Tokio tasks)  │
│  - Parse event              │
│  - Generate fingerprint     │
│  - Enrich metadata          │
└──────┬──────────────────────┘
       │
       ├──────────────┬──────────────┐
       ▼              ▼              ▼
┌──────────┐   ┌──────────┐   ┌──────────┐
│  Insert  │   │  Update  │   │  Check   │
│  Event   │   │  Issue   │   │  Alerts  │
│          │   │  Stats   │   │ (future) │
└────┬─────┘   └────┬─────┘   └──────────┘
     │              │
     └──────┬───────┘
            ▼
     ┌──────────────┐
     │   SQLite     │
     │   Database   │
     └──────────────┘
```

---

## Technology Stack

### Backend
- **Axum**: Modern, ergonomic web framework
- **SeaORM**: Database abstraction layer (SQLite → Postgres migration path)
- **Tokio**: Async runtime
- **Serde**: JSON serialization
- **Tower**: Middleware (rate limiting, compression)
- **Argon2**: Password hashing

### Frontend
- **HTMX**: Interactivity without JavaScript frameworks
- **Tailwind CSS**: Utility-first styling (via CDN)
- **Askama**: Rust templating engine
- **Alpine.js**: Minimal JS for complex UI elements

### Database
- **SQLite**: Initial storage (via rusqlite/SeaORM)
- **Migration Path**: SeaORM supports PostgreSQL, MySQL, MariaDB

---

## Project Structure

```
sentinel/
├── Cargo.toml
├── migrations/               # Database migrations
│   ├── 001_initial_schema.sql
│   └── ...
├── src/
│   ├── main.rs              # Application entry point
│   ├── config.rs            # Configuration management
│   ├── api/                 # HTTP handlers
│   │   ├── mod.rs
│   │   ├── ingestion.rs     # Event ingestion endpoints
│   │   ├── projects.rs      # Project management
│   │   └── issues.rs        # Issue viewing/management
│   ├── models/              # Database models (SeaORM entities)
│   │   ├── mod.rs
│   │   ├── event.rs
│   │   ├── issue.rs
│   │   ├── project.rs
│   │   └── organization.rs
│   ├── processing/          # Event processing logic
│   │   ├── mod.rs
│   │   ├── parser.rs        # Event parsing
│   │   ├── fingerprint.rs   # Grouping logic
│   │   └── worker.rs        # Background workers
│   ├── database/            # Database abstraction
│   │   ├── mod.rs
│   │   └── pool.rs
│   ├── auth/                # Authentication
│   │   ├── mod.rs
│   │   └── middleware.rs
│   ├── templates/           # Askama templates
│   │   ├── base.html
│   │   ├── dashboard.html
│   │   ├── issues.html
│   │   └── components/      # HTMX partials
│   └── types/               # Shared types
│       ├── mod.rs
│       └── events.rs        # Event schema types
├── static/                  # Static assets
│   ├── styles.css
│   └── favicon.ico
└── tests/
    ├── integration/
    └── unit/
```

---

## Phase 1: MVP Features

### Milestone 1: Core Ingestion
- ✅ Project creation & management
- ✅ DSN key generation
- ✅ Event ingestion endpoint
- ✅ Basic event storage
- ✅ SQLite schema

### Milestone 2: Issue Grouping
- ✅ Fingerprint generation
- ✅ Issue aggregation
- ✅ Event → Issue mapping
- ✅ Basic stats (event count, last seen)

### Milestone 3: Web UI
- ✅ Dashboard with project list
- ✅ Issue list (paginated, HTMX)
- ✅ Issue detail page
- ✅ Stack trace viewer
- ✅ Mark as resolved/ignored

### Milestone 4: SDK Support
- ✅ Envelope format parser
- ✅ Compatible with Sentry SDK protocol
- ✅ Support error events
- ✅ Support transaction events (basic)

---

## Phase 2: Enhanced Features

1. **Search & Filtering**
   - Full-text search on events
   - Filter by level, environment, release
   - Time range selection

2. **User Management**
   - Multi-user support
   - Role-based access (admin, member)
   - Organization/team structure

3. **Alerts**
   - Email notifications
   - Webhook integrations
   - Alert rules configuration

4. **Performance**
   - Database query optimization
   - Event sampling
   - Archival strategy

5. **Source Maps**
   - Upload source maps
   - Symbolicate JavaScript errors
   - Line mapping

---

## Database Migration Strategy

### SQLite → PostgreSQL Migration
Using SeaORM makes this straightforward:

```rust
// Database-agnostic code
let db = Database::connect(&config.database_url).await?;

// Works with:
// - sqlite://./sentinel.db
// - postgres://user:pass@localhost/sentinel
// - mysql://user:pass@localhost/sentinel
```

**Migration Steps**:
1. Export data from SQLite
2. Update connection string
3. Run migrations on new database
4. Import data
5. Switch over

---

## Configuration

**sentinel.toml**:
```toml
[server]
host = "0.0.0.0"
port = 8080

[database]
# SQLite
url = "sqlite://./sentinel.db"
# Or PostgreSQL
# url = "postgres://user:pass@localhost/sentinel"

max_connections = 5

[processing]
worker_count = 4
queue_size = 10000

[retention]
# Days to keep events
event_retention = 90
resolved_issue_retention = 30

[security]
secret_key = "your-secret-key-here"
allowed_origins = ["*"]

[features]
enable_source_maps = false
enable_performance_monitoring = false
```

---

## API Compatibility

### Sentry SDK Compatibility
The ingestion endpoint will be compatible with official Sentry SDKs:

```javascript
// JavaScript SDK
Sentry.init({
  dsn: "http://public_key@localhost:8080/project_id",
  // All other Sentry options work
});
```

**Envelope Format Support**:
- Error events
- Transaction events (basic)
- User feedback (basic)
- Attachments (future)

---

## Security Considerations

1. **DSN Keys**: Public key for ingestion, secret key for API
2. **Rate Limiting**: Per-project rate limits
3. **Authentication**: Session-based auth for web UI
4. **API Authentication**: Token-based for API access
5. **Input Validation**: Strict schema validation
6. **SQL Injection**: Prevented by SeaORM parameterization

---

## Deployment

### Single Binary Deployment
```bash
# Build release binary
cargo build --release

# Run with config
./target/release/sentinel --config sentinel.toml

# Or with environment variables
DATABASE_URL=sqlite://./data/sentinel.db \
SECRET_KEY=secret \
./target/release/sentinel
```

### Docker Deployment
```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/sentinel /usr/local/bin/
EXPOSE 8080
CMD ["sentinel"]
```

---

## Performance Targets (MVP)

- **Ingestion Latency**: < 50ms p95 (return 200 to SDK)
- **Processing Latency**: < 500ms p95 (event in database)
- **Dashboard Load**: < 200ms p95
- **Throughput**: 1000 events/second (single instance)
- **Database Size**: Optimized for millions of events

---

## Future Enhancements

1. **Distributed Tracing**: OpenTelemetry integration
2. **Session Replay**: Record user sessions
3. **Release Tracking**: Deploy notifications
4. **Integrations**: Slack, PagerDuty, Jira
5. **Mobile Support**: iOS/Android SDKs
6. **Metrics**: Custom metrics ingestion
7. **Profiling**: CPU/memory profiling data

---

## Comparison with Sentry

| Feature | Sentry | Sentinel (MVP) |
|---------|--------|----------------|
| Ingestion | Relay (Rust) + Kafka | Axum + Channels |
| Storage | PostgreSQL + ClickHouse | SQLite |
| Frontend | React | HTMX |
| Workers | Celery (Python) | Tokio Tasks |
| Dependencies | Many (Kafka, Redis, etc.) | Minimal (SQLite only) |
| Deployment | Complex (many services) | Single binary |
| Scalability | Massive | Moderate (1M+ events/day) |
| Features | Extensive | Core only |

---

## Development Roadmap

### Week 1-2: Foundation
- [ ] Project setup (Cargo workspace)
- [ ] Database schema & migrations
- [ ] SeaORM models
- [ ] Basic Axum server

### Week 3-4: Ingestion
- [ ] Envelope parser
- [ ] Event validation
- [ ] Async worker pool
- [ ] Event storage

### Week 5-6: Issue Management
- [ ] Fingerprint algorithm
- [ ] Issue grouping logic
- [ ] Stats aggregation
- [ ] Search functionality

### Week 7-8: Web UI
- [ ] HTMX templates
- [ ] Dashboard
- [ ] Issue list & detail
- [ ] Authentication

### Week 9-10: Polish
- [ ] SDK testing
- [ ] Performance optimization
- [ ] Documentation
- [ ] Docker packaging

---

## Next Steps

1. **Set up Cargo workspace**: Create the project structure
2. **Define Event Schema**: Implement Sentry-compatible event types
3. **Build Ingestion Endpoint**: Start with simple event acceptance
4. **Create Database Layer**: SeaORM models and migrations
5. **Implement Worker Pool**: Async event processing
6. **Build HTMX Frontend**: Server-rendered dashboard

Let's start building! 🚀
