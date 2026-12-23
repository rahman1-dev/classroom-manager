use axum::{
    http::{HeaderMap, StatusCode},
};
use sqlx::{Row, SqlitePool};

pub struct AuthUser {
    pub id: i64,
    pub username: String,
    pub role: String,
    pub table_id: Option<i64>,
    pub seat_id: Option<i64>,
}

pub async fn get_current_user(
    headers: &HeaderMap,
    pool: &SqlitePool,
) -> Result<AuthUser, StatusCode> {

    let user_id = headers
        .get("x-user-id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i64>().ok())
        .filter(|id| *id > 0)
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let row = sqlx::query(
        "
        SELECT id, username, role, table_id, seat_id
        FROM users
        WHERE id = ?
        "
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(AuthUser {
        id: row.get("id"),
        username: row.get("username"),
        role: row.get("role"),
        table_id: row.get("table_id"),
        seat_id: row.get("seat_id"),
    })
}