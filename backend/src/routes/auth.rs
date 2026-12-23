use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::get,
    Json, Router,
};

use serde::Serialize;
use sqlx::SqlitePool;

use crate::middleware::auth::get_current_user;

#[derive(Serialize)]
struct UserResponse {
    id: i64,
    username: String,
    role: String,
    table_id: Option<i64>,
    seat_id: Option<i64>,
}

// GET /api/me
async fn get_me(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, StatusCode> {

    let user = get_current_user(&headers, &pool).await?;

    Ok(Json(UserResponse {
        id: user.id,
        username: user.username,
        role: user.role,
        table_id: user.table_id,
        seat_id: user.seat_id,
    }))
}

pub fn auth_routes() -> Router<SqlitePool> {
    Router::new()
        .route("/api/me", get(get_me))
}