use sea_orm::{Database, DatabaseConnection, DbErr};
use std::time::Duration;

pub mod error;
pub mod seed;

pub use error::{DatabaseError, DbResult};
pub use seed::seed_development_data;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod relationship_tests;

/// Initialize database connection with custom error handling
pub async fn connect(database_url: &str) -> DbResult<DatabaseConnection> {
    let mut opt = sea_orm::ConnectOptions::new(database_url.to_owned());
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(true);

    Database::connect(opt)
        .await
        .map_err(|e| DatabaseError::ConnectionError(format!("Failed to connect to database: {}", e)))
}

/// Check database connection health
pub async fn health_check(db: &DatabaseConnection) -> DbResult<()> {
    use sea_orm::ConnectionTrait;
    use sea_orm::Statement;

    // Execute a simple query to verify the connection is alive
    let backend = db.get_database_backend();
    let query = match backend {
        sea_orm::DatabaseBackend::Sqlite => "SELECT 1",
        sea_orm::DatabaseBackend::Postgres => "SELECT 1",
        sea_orm::DatabaseBackend::MySql => "SELECT 1",
    };

    db.execute(Statement::from_string(backend, query.to_string()))
        .await
        .map_err(|e| DatabaseError::ConnectionError(format!("Health check failed: {}", e)))?;

    Ok(())
}

/// Run database migrations with improved error handling
pub async fn migrate(db: &DatabaseConnection) -> DbResult<()> {
    use sea_orm::Statement;
    use sea_orm::ConnectionTrait;

    tracing::info!("Running database migrations...");

    // Read migration SQL file
    let migration_sql = include_str!("../../migrations/001_initial_schema.sql");

    // Remove comment-only lines and blank lines before processing
    let cleaned_sql: String = migration_sql
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with("--")
        })
        .collect::<Vec<&str>>()
        .join("\n");

    // Split into individual statements and execute them
    let statements: Vec<String> = cleaned_sql
        .split(';')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    tracing::debug!("Total statements to execute: {}", statements.len());

    for (idx, stmt) in statements.iter().enumerate() {
        if stmt.is_empty() {
            continue;
        }

        tracing::debug!("Executing migration statement {}/{}: {}", idx + 1, statements.len(), &stmt[..std::cmp::min(50, stmt.len())]);

        // Execute each statement
        let statement = Statement::from_string(db.get_database_backend(), stmt.clone());
        db.execute(statement).await.map_err(|e| {
            let error_msg = format!(
                "Migration failed at statement {}/{}: {}",
                idx + 1,
                statements.len(),
                e
            );
            tracing::error!("{}", error_msg);
            tracing::error!("Failed statement: {}", stmt);
            DatabaseError::MigrationError(error_msg)
        })?;
    }

    tracing::info!("Database migrations completed successfully");
    Ok(())
}
