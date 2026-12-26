use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::post,
};

use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};

use crate::middleware::auth::get_current_user;

#[derive(Deserialize)]
pub struct CreateSeat {
    name: String,
}

#[derive(Serialize)]
pub struct Seat {
    id: i64,
    table_id: i64,
    name: String,
}

// POST /api/tables/:table_id/seats
// Only administrators can create seats.
async fn create_seat(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Path(table_id): Path<i64>,
    Json(payload): Json<CreateSeat>,
) -> Result<(StatusCode, Json<Seat>), (StatusCode, String)> {
    // Step 1: Authenticate user
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    // Step 2: Check admin permission
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can create seats".to_string(),
        ));
    }

    // Step 3: Validate input
    let name = payload.name.trim();

    if table_id <= 0 || name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid table ID or seat name".to_string(),
        ));
    }

    // Step 4: Insert seat into database
    let result = sqlx::query(
        "INSERT INTO seats (table_id, name)
         SELECT id, ? FROM room_tables WHERE id = ?
         ON CONFLICT(table_id, name) DO NOTHING",
    )
    .bind(name)
    .bind(table_id)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create seat".to_string(),
        )
    })?;

    // Step 5: Check insertion result
    if result.rows_affected() == 0 {
        return Err((
            StatusCode::CONFLICT,
            "Table does not exist or seat already exists".to_string(),
        ));
    }

    // Step 6: Retrieve created seat
    let row = sqlx::query(
        "SELECT id, table_id, name FROM seats
         WHERE table_id = ? AND name = ?",
    )
    .bind(table_id)
    .bind(name)
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve seat".to_string(),
        )
    })?;

    let seat = Seat {
        id: row.get("id"),
        table_id: row.get("table_id"),
        name: row.get("name"),
    };

    Ok((StatusCode::CREATED, Json(seat)))
}

// GET /api/tables/:table_id/seats
// Anyone can view seats.
async fn get_seats(
    State(pool): State<SqlitePool>,
    Path(table_id): Path<i64>,
) -> Result<Json<Vec<Seat>>, StatusCode> {
    let rows = sqlx::query(
        "SELECT id, table_id, name FROM seats
         WHERE table_id = ? ORDER BY id",
    )
    .bind(table_id)
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let seats = rows
        .iter()
        .map(|row| Seat {
            id: row.get("id"),
            table_id: row.get("table_id"),
            name: row.get("name"),
        })
        .collect();

    Ok(Json(seats))
}

// Register routes
pub fn seat_routes() -> Router<SqlitePool> {
    Router::new().route(
        "/api/tables/{table_id}/seats",
        post(create_seat).get(get_seats),
    )
}
