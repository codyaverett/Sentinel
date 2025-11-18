use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;
use crate::AppState;

// Get project statistics
pub async fn get_stats(
    State(_state): State<AppState>,
    Path(_project_id): Path<i32>,
) -> impl IntoResponse {
    // TODO: Fetch real project stats from database
    Json(json!({
        "total_events": 0,
        "total_issues": 0,
        "events_24h": 0,
        "issues_24h": 0
    }))
}
