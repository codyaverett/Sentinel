use anyhow::Result;
use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod config;
mod database;
mod models;
mod processing;
mod types;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sentinel=debug,tower_http=debug,axum=trace".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = config::Config::load()?;
    
    tracing::info!("Starting Sentinel error tracking system");
    tracing::info!("Database: {}", config.database.url);

    // Initialize database connection pool
    let db = database::connect(&config.database.url).await
        .map_err(|e| anyhow::anyhow!("Database connection failed: {}", e))?;

    // Run database migrations
    database::migrate(&db).await
        .map_err(|e| anyhow::anyhow!("Database migration failed: {}", e))?;

    // Seed development data if requested
    if std::env::var("SEED_DB").is_ok() {
        tracing::info!("SEED_DB environment variable detected, seeding database...");
        database::seed_development_data(&db).await
            .map_err(|e| anyhow::anyhow!("Database seeding failed: {}", e))?;
    }

    // Create processing channel
    let (event_tx, event_rx) = tokio::sync::mpsc::channel(config.processing.queue_size);

    // Start background workers
    processing::start_workers(db.clone(), event_rx, config.processing.worker_count);

    // Build the application router
    let app = Router::new()
        // Health check
        .route("/health", get(api::health))

        // Sentry-compatible ingestion endpoints
        .route("/api/:project_id/envelope/", post(api::ingestion::handle_envelope))
        .route("/api/:project_id/store/", post(api::ingestion::handle_store))
        
        // Web UI routes (HTMX)
        .route("/", get(api::dashboard::index))
        .route("/projects/:slug", get(api::dashboard::project_detail))
        .route("/issues/:id", get(api::dashboard::issue_detail))
        
        // API routes
        .route("/api/projects/:id/stats", get(api::projects::get_stats))
        .route("/api/issues/:id/events", get(api::issues::get_events))
        
        // State
        .with_state(AppState {
            db: db.clone(),
            event_tx,
        })
        
        // Middleware
        .layer(CompressionLayer::new())
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    // Start the server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.server.port));
    tracing::info!("Listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

#[derive(Clone)]
pub struct AppState {
    pub db: sea_orm::DatabaseConnection,
    pub event_tx: tokio::sync::mpsc::Sender<types::SentryEvent>,
}
