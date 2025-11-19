pub mod ingestion;
pub mod dashboard;
pub mod projects;
pub mod issues;

use axum::{
    response::{IntoResponse, Json},
    http::StatusCode,
    extract::State,
};
use serde_json::json;

// Health check endpoint with database status
pub async fn health(State(state): State<crate::AppState>) -> impl IntoResponse {
    // Check database connection
    match crate::database::health_check(&state.db).await {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({
                "status": "healthy",
                "database": "connected"
            }))
        ),
        Err(e) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "status": "unhealthy",
                "database": "disconnected",
                "error": e.to_string()
            }))
        ),
    }
}
