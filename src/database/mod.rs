use sea_orm::{Database, DatabaseConnection, DbErr};
use std::time::Duration;

/// Initialize database connection
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    let mut opt = sea_orm::ConnectOptions::new(database_url.to_owned());
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(true);

    Database::connect(opt).await
}

/// Run database migrations
pub async fn migrate(_db: &DatabaseConnection) -> Result<(), DbErr> {
    // TODO: Implement migration runner
    // For now, we'll assume migrations are run manually
    tracing::info!("Database migrations will be implemented in Phase 1, Week 2");
    Ok(())
}
