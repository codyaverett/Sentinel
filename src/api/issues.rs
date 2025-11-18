use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;
use crate::AppState;

// Get issue events
pub async fn get_events(
    State(_state): State<AppState>,
    Path(_issue_id): Path<i32>,
) -> impl IntoResponse {
    // TODO: Fetch real issue events from database
    Json(json!({
        "events": [],
        "total": 0
    }))
}
