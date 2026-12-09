use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use shared::{Monitor, NewMonitor};
use crate::state::AppState;

pub async fn list_monitors(
    State(state): State<AppState>
) -> Result<Json<Vec<Monitor>>, StatusCode> {
    let monitors = sqlx::query_as!(
        Monitor,
        r#"
            SELECT id, url, is_up, status_code, response_ms,
            EXTRACT(EPOCH FROM now() - last_checked_at)::BIGINT AS "checked_secs_ago?"
            FROM monitors
            ORDER BY id
        "#
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(monitors))
}

pub async fn create_monitor(
    State(state): State<AppState>,
    Json(new_monitor): Json<NewMonitor>,
) -> Result<(StatusCode, Json<Monitor>), StatusCode> {
    let monitor = sqlx::query_as!(
        Monitor,
        r#"
            INSERT INTO monitors (url) VALUES($1)
            RETURNING id, url, is_up, status_code, response_ms,
            EXTRACT(EPOCH FROM now() - last_checked_at)::BIGINT AS "checked_secs_ago?"
        "#,
        new_monitor.url
    )
    .fetch_one(&state.pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED,Json(monitor)))
}