use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{patch, post},
};

use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};

use crate::middleware::auth::get_current_user;

#[derive(Deserialize)]
pub struct CreateRoom {
    name: String,
}

#[derive(Deserialize)]
pub struct UpdateRoom {
    name: String,
}

#[derive(Serialize)]
pub struct Room {
    id: i64,
    name: String,
}

// CREATE CLASS
async fn create_room(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Json(payload): Json<CreateRoom>,
) -> Result<(StatusCode, Json<Room>), (StatusCode, String)> {
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can create rooms".to_string(),
        ));
    }

    let name = payload.name.trim();

    if name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Room name cannot be empty".to_string(),
        ));
    }

    let result = sqlx::query(
        "INSERT INTO rooms (name)
         VALUES (?)
         ON CONFLICT(name) DO NOTHING",
    )
    .bind(name)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create room".to_string(),
        )
    })?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::CONFLICT, "Room already exists".to_string()));
    }

    let row = sqlx::query("SELECT id, name FROM rooms WHERE name = ?")
        .bind(name)
        .fetch_one(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to retrieve room".to_string(),
            )
        })?;

    Ok((
        StatusCode::CREATED,
        Json(Room {
            id: row.get("id"),
            name: row.get("name"),
        }),
    ))
}

// VIEW ALL CLASSES
async fn get_rooms(State(pool): State<SqlitePool>) -> Result<Json<Vec<Room>>, StatusCode> {
    let rows = sqlx::query("SELECT id, name FROM rooms ORDER BY id")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rooms = rows
        .iter()
        .map(|row| Room {
            id: row.get("id"),
            name: row.get("name"),
        })
        .collect();

    Ok(Json(rooms))
}

// EDIT CLASS
async fn update_room(
    State(pool): State<SqlitePool>,
    Path(room_id): Path<i64>,
    headers: HeaderMap,
    Json(payload): Json<UpdateRoom>,
) -> Result<Json<Room>, (StatusCode, String)> {
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can edit rooms".to_string(),
        ));
    }

    let name = payload.name.trim();

    if name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Room name cannot be empty".to_string(),
        ));
    }

    let result = sqlx::query("UPDATE rooms SET name = ? WHERE id = ?")
        .bind(name)
        .bind(room_id)
        .execute(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::CONFLICT,
                "Room name already exists or update failed".to_string(),
            )
        })?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Class not found".to_string()));
    }

    Ok(Json(Room {
        id: room_id,
        name: name.to_string(),
    }))
}

// DELETE CLASS
async fn delete_room(
    State(pool): State<SqlitePool>,
    Path(room_id): Path<i64>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, String)> {
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can delete rooms".to_string(),
        ));
    }

    let mut tx = pool.begin().await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to start deletion".to_string(),
        )
    })?;

    // Check whether the room exists.
    let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM rooms WHERE id = ?")
        .bind(room_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to check class".to_string(),
            )
        })?;

    if exists == 0 {
        return Err((StatusCode::NOT_FOUND, "Class not found".to_string()));
    }

    // Delete subtasks belonging to this room's tasks.
    sqlx::query(
        "DELETE FROM subtasks
         WHERE task_id IN (
             SELECT id FROM tasks WHERE room_id = ?
         )",
    )
    .bind(room_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to delete subtasks".to_string(),
        )
    })?;

    // Delete tasks belonging to this room.
    sqlx::query("DELETE FROM tasks WHERE room_id = ?")
        .bind(room_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete tasks".to_string(),
            )
        })?;

    // Delete seats belonging to this room's tables.
    // Assigned users will automatically have seat_id set to NULL.
    sqlx::query(
        "DELETE FROM seats
         WHERE table_id IN (
             SELECT id FROM room_tables WHERE room_id = ?
         )",
    )
    .bind(room_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to delete seats".to_string(),
        )
    })?;

    // Delete tables belonging to this room.
    // Assigned users will automatically have table_id set to NULL.
    sqlx::query("DELETE FROM room_tables WHERE room_id = ?")
        .bind(room_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete tables".to_string(),
            )
        })?;

    // Finally, delete the selected room.
    sqlx::query("DELETE FROM rooms WHERE id = ?")
        .bind(room_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete class".to_string(),
            )
        })?;

    // Commit all deletion operations.
    tx.commit().await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to complete class deletion".to_string(),
        )
    })?;

    Ok(StatusCode::NO_CONTENT)
}

// ROOM API ROUTES
pub fn room_routes() -> Router<SqlitePool> {
    Router::new()
        .route("/api/rooms", post(create_room).get(get_rooms))
        .route(
            "/api/rooms/{room_id}",
            patch(update_room).delete(delete_room),
        )
}
