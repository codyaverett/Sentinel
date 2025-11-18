use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Html},
};
use crate::AppState;

// Dashboard home page
pub async fn index(
    State(_state): State<AppState>,
) -> impl IntoResponse {
    // TODO: Render dashboard template with project list
    Html("<h1>Sentinel Dashboard</h1><p>Dashboard coming soon...</p>")
}

// Project detail page
pub async fn project_detail(
    State(_state): State<AppState>,
    Path(_project_id): Path<i32>,
) -> impl IntoResponse {
    // TODO: Render project detail template with issue list
    Html("<h1>Project Detail</h1><p>Project detail coming soon...</p>")
}

// Issue detail page
pub async fn issue_detail(
    State(_state): State<AppState>,
    Path((_project_id, _issue_id)): Path<(i32, i32)>,
) -> impl IntoResponse {
    // TODO: Render issue detail template with events
    Html("<h1>Issue Detail</h1><p>Issue detail coming soon...</p>")
}
