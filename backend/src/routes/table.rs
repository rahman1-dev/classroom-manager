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
pub struct CreateTable {
    name: String,
}

#[derive(Serialize)]
pub struct RoomTable {
    id: i64,
    room_id: i64,
    name: String,
}

// POST /api/rooms/:room_id/tables
// Only administrators can create tables.
async fn create_table(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Path(room_id): Path<i64>,
    Json(payload): Json<CreateTable>,
) -> Result<(StatusCode, Json<RoomTable>), (StatusCode, String)> {
    // Step 1: Authenticate user
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    // Step 2: Check admin permission
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can create tables".to_string(),
        ));
    }

    // Step 3: Validate input
    let name = payload.name.trim();

    if room_id <= 0 || name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid room ID or table name".to_string(),
        ));
    }

    // Step 4: Insert table into database
    let result = sqlx::query(
        "INSERT INTO room_tables (room_id, name)
         SELECT id, ? FROM rooms WHERE id = ?
         ON CONFLICT(room_id, name) DO NOTHING",
    )
    .bind(name)
    .bind(room_id)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create table".to_string(),
        )
    })?;

    // Step 5: Check insertion result
    if result.rows_affected() == 0 {
        return Err((
            StatusCode::CONFLICT,
            "Room does not exist or table already exists".to_string(),
        ));
    }

    // Step 6: Retrieve created table
    let row = sqlx::query(
        "SELECT id, room_id, name FROM room_tables
         WHERE room_id = ? AND name = ?",
    )
    .bind(room_id)
    .bind(name)
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve table".to_string(),
        )
    })?;

    let table = RoomTable {
        id: row.get("id"),
        room_id: row.get("room_id"),
        name: row.get("name"),
    };

    // Automatically create two seats for every new table.
    for seat_number in 1..=2 {
        let seat_name = format!("Seat {}", seat_number);

        sqlx::query(
            "INSERT INTO seats (table_id, name)
         VALUES (?, ?)
         ON CONFLICT(table_id, name) DO NOTHING",
        )
        .bind(table.id)
        .bind(seat_name)
        .execute(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create default seats".to_string(),
            )
        })?;
    }

    Ok((StatusCode::CREATED, Json(table)))
}

// GET /api/rooms/:room_id/tables
// Anyone can view tables.
async fn get_tables(
    State(pool): State<SqlitePool>,
    Path(room_id): Path<i64>,
) -> Result<Json<Vec<RoomTable>>, StatusCode> {
    let rows = sqlx::query(
        "SELECT id, room_id, name FROM room_tables
         WHERE room_id = ? ORDER BY id",
    )
    .bind(room_id)
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let tables = rows
        .iter()
        .map(|row| RoomTable {
            id: row.get("id"),
            room_id: row.get("room_id"),
            name: row.get("name"),
        })
        .collect();

    Ok(Json(tables))
}

// Register routes
pub fn table_routes() -> Router<SqlitePool> {
    Router::new().route(
        "/api/rooms/{room_id}/tables",
        post(create_table).get(get_tables),
    )
}
