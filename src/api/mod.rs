pub mod ingestion;
pub mod dashboard;
pub mod projects;
pub mod issues;

use axum::{response::IntoResponse, http::StatusCode};

// Health check endpoint
pub async fn health() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}
