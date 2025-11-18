# Implementation Guide - Sentinel Error Tracking

This guide walks through implementing the core functionality step-by-step.

## Phase 1: Core Foundation (Week 1-2)

### Step 1: Project Setup ✅

Already complete! We have:
- `Cargo.toml` with dependencies
- Basic project structure
- Configuration system
- Event type definitions
- Initial database schema

### Step 2: Database Layer

**File**: `src/database/mod.rs`

```rust
use anyhow::Result;
use sea_orm::{Database, DatabaseConnection};

pub async fn connect(database_url: &str) -> Result<DatabaseConnection> {
    let db = Database::connect(database_url).await?;
    Ok(db)
}

pub async fn migrate(db: &DatabaseConnection) -> Result<()> {
    // Read and execute migration files
    let migration_sql = include_str!("../../migrations/001_initial_schema.sql");
    
    // Execute migration (SQLite specific)
    use sea_orm::ConnectionTrait;
    db.execute_unprepared(migration_sql).await?;
    
    Ok(())
}
```

**File**: `src/database/pool.rs`

```rust
use sea_orm::DatabaseConnection;

#[derive(Clone)]
pub struct DbPool {
    pub conn: DatabaseConnection,
}

impl DbPool {
    pub fn new(conn: DatabaseConnection) -> Self {
        Self { conn }
    }
}
```

### Step 3: SeaORM Models

**File**: `src/models/project.rs`

```rust
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "projects")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub organization_id: i32,
    pub name: String,
    pub slug: String,
    pub platform: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::organization::Entity",
        from = "Column::OrganizationId",
        to = "super::organization::Column::Id"
    )]
    Organization,
    #[sea_orm(has_many = "super::event::Entity")]
    Events,
    #[sea_orm(has_many = "super::issue::Entity")]
    Issues,
}

impl Related<super::organization::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Organization.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
```

**File**: `src/models/event.rs`

```rust
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "events")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub event_id: String,
    pub issue_id: Option<i32>,
    pub project_id: i32,
    pub fingerprint: String,
    pub platform: Option<String>,
    pub message: Option<String>,
    pub level: String,
    pub logger: Option<String>,
    pub server_name: Option<String>,
    pub timestamp: chrono::NaiveDateTime,
    pub received_at: chrono::NaiveDateTime,
    
    // JSON fields
    pub exception: Option<String>,
    pub stacktrace: Option<String>,
    pub breadcrumbs: Option<String>,
    pub tags: Option<String>,
    pub contexts: Option<String>,
    pub user_context: Option<String>,
    pub request: Option<String>,
    pub extra: Option<String>,
    
    pub environment: Option<String>,
    pub release: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::project::Entity",
        from = "Column::ProjectId",
        to = "super::project::Column::Id"
    )]
    Project,
    #[sea_orm(
        belongs_to = "super::issue::Entity",
        from = "Column::IssueId",
        to = "super::issue::Column::Id"
    )]
    Issue,
}

impl Related<super::project::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Project.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
```

Similar models needed for:
- `src/models/issue.rs`
- `src/models/organization.rs`
- `src/models/project_key.rs`

### Step 4: Module Structure

**File**: `src/types/mod.rs`

```rust
pub mod events;
pub use events::*;
```

**File**: `src/models/mod.rs`

```rust
pub mod project;
pub mod event;
pub mod issue;
pub mod organization;
pub mod project_key;
```

**File**: `src/api/mod.rs`

```rust
use axum::response::Html;

pub mod ingestion;
pub mod dashboard;
pub mod projects;
pub mod issues;

// Simple health check
pub async fn health() -> Html<&'static str> {
    Html("<h1>Sentinel is running!</h1>")
}
```

---

## Phase 2: Event Ingestion (Week 3-4)

### Step 5: DSN Parsing

**File**: `src/api/ingestion.rs`

```rust
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{types::SentryEvent, AppState};

#[derive(Debug, Deserialize)]
pub struct StoreRequest {
    #[serde(flatten)]
    pub event: SentryEvent,
}

#[derive(Debug, Serialize)]
pub struct StoreResponse {
    pub id: String,
}

/// Handle envelope format (newer SDK format)
pub async fn handle_envelope(
    State(state): State<AppState>,
    body: String,
) -> Result<Json<StoreResponse>, StatusCode> {
    // Parse envelope format
    let envelope = parse_envelope(&body)?;
    
    // Extract DSN from envelope headers
    let dsn = envelope.headers.dsn.ok_or(StatusCode::BAD_REQUEST)?;
    let (public_key, project_id) = parse_dsn(&dsn)?;
    
    // Validate DSN
    validate_dsn(&state.db, &public_key, project_id).await?;
    
    // Extract event from envelope
    let event = extract_event_from_envelope(envelope)?;
    
    // Send to processing queue
    let event_id = event.event_id.clone();
    state.event_tx.send(crate::types::IncomingEvent {
        project_id,
        public_key,
        event,
        received_at: chrono::Utc::now(),
    }).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(StoreResponse { id: event_id }))
}

/// Handle legacy store format (older SDKs)
pub async fn handle_store(
    State(state): State<AppState>,
    Path(project_id): Path<i32>,
    Json(req): Json<StoreRequest>,
) -> Result<Json<StoreResponse>, StatusCode> {
    // TODO: Extract public_key from auth header
    let public_key = "default".to_string();
    
    let event_id = req.event.event_id.clone();
    
    state.event_tx.send(crate::types::IncomingEvent {
        project_id,
        public_key,
        event: req.event,
        received_at: chrono::Utc::now(),
    }).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    Ok(Json(StoreResponse { id: event_id }))
}

// Helper functions

fn parse_envelope(body: &str) -> Result<crate::types::Envelope, StatusCode> {
    // Envelope format:
    // {headers}\n
    // {item_headers}\n
    // {item_payload}\n
    
    let mut lines = body.lines();
    
    let headers_line = lines.next().ok_or(StatusCode::BAD_REQUEST)?;
    let headers: crate::types::EnvelopeHeaders = 
        serde_json::from_str(headers_line).map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let mut items = Vec::new();
    while let Some(item_headers_line) = lines.next() {
        if item_headers_line.is_empty() {
            break;
        }
        
        let item_headers: crate::types::EnvelopeItemHeaders =
            serde_json::from_str(item_headers_line).map_err(|_| StatusCode::BAD_REQUEST)?;
        
        let payload_line = lines.next().ok_or(StatusCode::BAD_REQUEST)?;
        let payload: serde_json::Value =
            serde_json::from_str(payload_line).map_err(|_| StatusCode::BAD_REQUEST)?;
        
        items.push(crate::types::EnvelopeItem {
            headers: item_headers,
            payload,
        });
    }
    
    Ok(crate::types::Envelope { headers, items })
}

fn parse_dsn(dsn: &str) -> Result<(String, i32), StatusCode> {
    // DSN format: http://public_key@host:port/project_id
    let url = url::Url::parse(dsn).map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let public_key = url.username().to_string();
    if public_key.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    
    let project_id: i32 = url.path()
        .trim_start_matches('/')
        .parse()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    Ok((public_key, project_id))
}

async fn validate_dsn(
    db: &sea_orm::DatabaseConnection,
    public_key: &str,
    project_id: i32,
) -> Result<(), StatusCode> {
    use sea_orm::*;
    use crate::models::project_key;
    
    let key = project_key::Entity::find()
        .filter(project_key::Column::PublicKey.eq(public_key))
        .filter(project_key::Column::ProjectId.eq(project_id))
        .filter(project_key::Column::IsActive.eq(true))
        .one(db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if key.is_none() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    
    Ok(())
}

fn extract_event_from_envelope(envelope: crate::types::Envelope) -> Result<SentryEvent, StatusCode> {
    for item in envelope.items {
        if item.headers.item_type == "event" {
            let event: SentryEvent = serde_json::from_value(item.payload)
                .map_err(|_| StatusCode::BAD_REQUEST)?;
            return Ok(event);
        }
    }
    Err(StatusCode::BAD_REQUEST)
}
```

### Step 6: Event Processing Workers

**File**: `src/processing/mod.rs`

```rust
pub mod worker;
pub mod fingerprint;

use crate::types::IncomingEvent;
use tokio::sync::mpsc::Receiver;

pub fn start_workers(
    db: sea_orm::DatabaseConnection,
    mut rx: Receiver<IncomingEvent>,
    worker_count: usize,
) {
    for id in 0..worker_count {
        let db = db.clone();
        let mut rx = rx.clone();
        
        tokio::spawn(async move {
            tracing::info!("Worker {} started", id);
            
            while let Some(event) = rx.recv().await {
                if let Err(e) = worker::process_event(db.clone(), event).await {
                    tracing::error!("Worker {} error: {:?}", id, e);
                }
            }
            
            tracing::info!("Worker {} stopped", id);
        });
    }
}
```

**File**: `src/processing/worker.rs`

```rust
use anyhow::Result;
use sea_orm::*;

use crate::types::{IncomingEvent, SentryEvent};
use crate::models::{event, issue};

pub async fn process_event(
    db: DatabaseConnection,
    incoming: IncomingEvent,
) -> Result<()> {
    tracing::debug!("Processing event {}", incoming.event.event_id);
    
    let fingerprint = incoming.event.generate_fingerprint();
    
    // Find or create issue
    let issue = find_or_create_issue(
        &db,
        incoming.project_id,
        &fingerprint,
        &incoming.event,
    ).await?;
    
    // Insert event
    let event_model = event::ActiveModel {
        event_id: Set(incoming.event.event_id.clone()),
        issue_id: Set(Some(issue.id)),
        project_id: Set(incoming.project_id),
        fingerprint: Set(fingerprint),
        platform: Set(incoming.event.platform.clone()),
        message: Set(incoming.event.message.clone()),
        level: Set(incoming.event.level.to_string()),
        logger: Set(incoming.event.logger.clone()),
        server_name: Set(incoming.event.server_name.clone()),
        timestamp: Set(incoming.event.timestamp.naive_utc()),
        received_at: Set(incoming.received_at.naive_utc()),
        exception: Set(serialize_json(&incoming.event.exception)),
        stacktrace: Set(serialize_json(&incoming.event.stacktrace)),
        breadcrumbs: Set(serialize_json(&incoming.event.breadcrumbs)),
        tags: Set(Some(serde_json::to_string(&incoming.event.tags)?)),
        contexts: Set(Some(serde_json::to_string(&incoming.event.contexts)?)),
        user_context: Set(serialize_json(&incoming.event.user)),
        request: Set(serialize_json(&incoming.event.request)),
        extra: Set(Some(serde_json::to_string(&incoming.event.extra)?)),
        environment: Set(incoming.event.environment.clone()),
        release: Set(incoming.event.release.clone()),
        ..Default::default()
    };
    
    event_model.insert(&db).await?;
    
    // Update issue stats
    update_issue_stats(&db, issue.id).await?;
    
    tracing::info!("Event {} processed successfully", incoming.event.event_id);
    
    Ok(())
}

async fn find_or_create_issue(
    db: &DatabaseConnection,
    project_id: i32,
    fingerprint: &str,
    event: &SentryEvent,
) -> Result<issue::Model> {
    // Try to find existing issue
    if let Some(issue) = issue::Entity::find()
        .filter(issue::Column::ProjectId.eq(project_id))
        .filter(issue::Column::Fingerprint.eq(fingerprint))
        .one(db)
        .await? 
    {
        return Ok(issue);
    }
    
    // Create new issue
    let new_issue = issue::ActiveModel {
        project_id: Set(project_id),
        fingerprint: Set(fingerprint.to_string()),
        status: Set("unresolved".to_string()),
        level: Set(event.level.to_string()),
        title: Set(event.get_title()),
        culprit: Set(event.get_culprit()),
        first_seen: Set(event.timestamp.naive_utc()),
        last_seen: Set(event.timestamp.naive_utc()),
        event_count: Set(1),
        platform: Set(event.platform.clone()),
        ..Default::default()
    };
    
    let issue = new_issue.insert(db).await?;
    Ok(issue)
}

async fn update_issue_stats(db: &DatabaseConnection, issue_id: i32) -> Result<()> {
    use sea_orm::sea_query::Expr;
    
    issue::Entity::update_many()
        .col_expr(issue::Column::EventCount, Expr::col(issue::Column::EventCount).add(1))
        .col_expr(issue::Column::LastSeen, Expr::current_timestamp())
        .filter(issue::Column::Id.eq(issue_id))
        .exec(db)
        .await?;
    
    Ok(())
}

fn serialize_json<T: serde::Serialize>(value: &Option<T>) -> Option<String> {
    value.as_ref().and_then(|v| serde_json::to_string(v).ok())
}
```

---

## Phase 3: Web Dashboard (Week 5-6)

### Step 7: HTMX Templates

**File**: `src/templates/base.html`

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{% block title %}Sentinel{% endblock %}</title>
    <script src="https://unpkg.com/htmx.org@1.9.10"></script>
    <script src="https://cdn.tailwindcss.com"></script>
</head>
<body class="bg-gray-100">
    <nav class="bg-white shadow-lg">
        <div class="max-w-7xl mx-auto px-4">
            <div class="flex justify-between h-16">
                <div class="flex">
                    <div class="flex-shrink-0 flex items-center">
                        <h1 class="text-2xl font-bold">Sentinel</h1>
                    </div>
                    <div class="ml-10 flex items-center space-x-4">
                        <a href="/" class="text-gray-700 hover:text-gray-900">Dashboard</a>
                        <a href="/projects" class="text-gray-700 hover:text-gray-900">Projects</a>
                    </div>
                </div>
            </div>
        </div>
    </nav>
    
    <main class="max-w-7xl mx-auto px-4 py-8">
        {% block content %}{% endblock %}
    </main>
</body>
</html>
```

**File**: `src/templates/dashboard.html`

```html
{% extends "base.html" %}

{% block title %}Dashboard - Sentinel{% endblock %}

{% block content %}
<div class="space-y-6">
    <h2 class="text-3xl font-bold">Projects</h2>
    
    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
        {% for project in projects %}
        <a href="/projects/{{ project.slug }}" 
           class="block bg-white p-6 rounded-lg shadow hover:shadow-lg transition">
            <h3 class="text-xl font-semibold mb-2">{{ project.name }}</h3>
            <p class="text-gray-600">{{ project.platform }}</p>
            <div class="mt-4 text-sm text-gray-500">
                <span class="text-red-600 font-bold">{{ project.error_count }}</span> errors today
            </div>
        </a>
        {% endfor %}
    </div>
</div>
{% endblock %}
```

---

## Testing the Implementation

### Step 8: Create Test Script

**File**: `test_ingestion.sh`

```bash
#!/bin/bash

# Test event ingestion
curl -X POST http://localhost:8080/api/1/store/ \
  -H "Content-Type: application/json" \
  -d '{
    "event_id": "12345678901234567890123456789012",
    "timestamp": "2024-01-01T12:00:00Z",
    "platform": "javascript",
    "level": "error",
    "message": "Test error message",
    "exception": {
      "values": [{
        "type": "Error",
        "value": "Something went wrong",
        "stacktrace": {
          "frames": [{
            "filename": "app.js",
            "function": "onClick",
            "lineno": 42
          }]
        }
      }]
    }
  }'
```

### Step 9: Run the Server

```bash
# Set environment variables
export SENTINEL__DATABASE__URL="sqlite://./sentinel.db"
export SENTINEL__SECURITY__SECRET_KEY="dev-secret-key"

# Run in development mode
cargo run

# In another terminal, send test event
bash test_ingestion.sh

# Check database
sqlite3 sentinel.db "SELECT * FROM events LIMIT 5;"
sqlite3 sentinel.db "SELECT * FROM issues LIMIT 5;"
```

---

## Next Development Steps

1. **Complete the models**: Finish implementing all SeaORM entities
2. **Implement dashboard routes**: Build the HTMX views for browsing issues
3. **Add authentication**: Implement user login/logout
4. **Build issue detail page**: Show full event details and stack traces
5. **Add filtering**: Search and filter events by various criteria
6. **Implement actions**: Resolve, ignore, delete issues
7. **Create admin panel**: Manage projects, keys, users
8. **Add tests**: Unit and integration tests
9. **Performance optimization**: Add caching, optimize queries
10. **Documentation**: API docs, deployment guides

---

## Useful Commands

```bash
# Run with logging
RUST_LOG=debug cargo run

# Format code
cargo fmt

# Run clippy
cargo clippy -- -D warnings

# Build release
cargo build --release

# Run specific test
cargo test test_name -- --nocapture

# Check without building
cargo check

# Watch for changes (install cargo-watch first)
cargo install cargo-watch
cargo watch -x run
```

---

## Debugging Tips

1. **Enable SQL logging**: Set `RUST_LOG=sqlx=debug` to see all queries
2. **Check database directly**: Use `sqlite3 sentinel.db .schema` to inspect schema
3. **Test envelope parsing**: Create a test file with envelope format and parse it
4. **Monitor queue**: Log queue size to detect processing bottlenecks
5. **Use Postman/Insomnia**: Test API endpoints interactively

---

## Resources

- [Axum Documentation](https://docs.rs/axum)
- [SeaORM Book](https://www.sea-ql.org/SeaORM/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [HTMX Documentation](https://htmx.org/docs/)
- [Sentry Protocol Spec](https://develop.sentry.dev/sdk/event-payloads/)
- [Askama Templates](https://djc.github.io/askama/)

This should give you a solid foundation to build on! Start with the database layer and work your way up through ingestion to the web UI.
