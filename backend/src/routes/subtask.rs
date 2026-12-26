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
pub struct CreateSubtask {
    title: String,
}

#[derive(Serialize)]
pub struct Subtask {
    id: i64,
    task_id: i64,
    title: String,
    is_completed: bool,
}

// POST /api/tasks/:task_id/subtasks
// Only administrators can create subtasks.
async fn create_subtask(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Path(task_id): Path<i64>,
    Json(payload): Json<CreateSubtask>,
) -> Result<(StatusCode, Json<Subtask>), (StatusCode, String)> {
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can create subtasks".to_string(),
        ));
    }

    let title = payload.title.trim();

    if task_id <= 0 || title.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid task ID or subtask title".to_string(),
        ));
    }

    // Check whether the parent task exists and is already completed.
    let parent_task = sqlx::query("SELECT status FROM tasks WHERE id = ?")
        .bind(task_id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to check parent task".to_string(),
            )
        })?;

    let Some(parent_task) = parent_task else {
        return Err((StatusCode::NOT_FOUND, "Parent task not found".to_string()));
    };

    let parent_status: String = parent_task.get("status");

    if parent_status == "done" {
        return Err((
            StatusCode::CONFLICT,
            "Cannot add subtasks to a completed task".to_string(),
        ));
    }

    let result = sqlx::query(
        "INSERT INTO subtasks (task_id, title)
         SELECT id, ? FROM tasks WHERE id = ?",
    )
    .bind(title)
    .bind(task_id)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create subtask".to_string(),
        )
    })?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Parent task not found".to_string()));
    }

    let row = sqlx::query(
        "SELECT id, task_id, title, is_completed
         FROM subtasks WHERE id = ?",
    )
    .bind(result.last_insert_rowid())
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve subtask".to_string(),
        )
    })?;

    let subtask = Subtask {
        id: row.get("id"),
        task_id: row.get("task_id"),
        title: row.get("title"),
        is_completed: row.get::<i64, _>("is_completed") == 1,
    };

    Ok((StatusCode::CREATED, Json(subtask)))
}

// GET /api/tasks/:task_id/subtasks
async fn get_subtasks(
    State(pool): State<SqlitePool>,
    Path(task_id): Path<i64>,
) -> Result<Json<Vec<Subtask>>, StatusCode> {
    let rows = sqlx::query(
        "SELECT id, task_id, title, is_completed
         FROM subtasks WHERE task_id = ? ORDER BY id",
    )
    .bind(task_id)
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let subtasks = rows
        .iter()
        .map(|row| Subtask {
            id: row.get("id"),
            task_id: row.get("task_id"),
            title: row.get("title"),
            is_completed: row.get::<i64, _>("is_completed") == 1,
        })
        .collect();

    Ok(Json(subtasks))
}

// PATCH /api/subtasks/:subtask_id/complete
// Toggle subtask completion status.
async fn complete_subtask(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Path(subtask_id): Path<i64>,
) -> Result<Json<Subtask>, (StatusCode, String)> {
    // Step 1: Authenticate user
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    // Step 2: Validate subtask ID
    if subtask_id <= 0 {
        return Err((StatusCode::BAD_REQUEST, "Invalid subtask ID".to_string()));
    }

    // Step 3: Check subtask assignment permission
    let has_permission = sqlx::query(
        "SELECT subtasks.id
         FROM subtasks
         JOIN tasks ON subtasks.task_id = tasks.id
         WHERE subtasks.id = ?
         AND (
             ? = 'admin'
             OR tasks.seat_id = ?
             OR tasks.table_id = ?
             OR tasks.table_id = (
                 SELECT table_id
                 FROM seats
                 WHERE id = ?
             )
         )",
    )
    .bind(subtask_id)
    .bind(&user.role)
    .bind(user.seat_id)
    .bind(user.table_id)
    .bind(user.seat_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Permission check failed".to_string(),
        )
    })?
    .is_some();

    if !has_permission {
        return Err((
            StatusCode::FORBIDDEN,
            "You are not allowed to update this subtask".to_string(),
        ));
    }

    // Prevent reopening a completed subtask when its parent is Done.
    let current_state = sqlx::query(
        "SELECT tasks.status, subtasks.is_completed
     FROM subtasks
     JOIN tasks ON subtasks.task_id = tasks.id
     WHERE subtasks.id = ?",
    )
    .bind(subtask_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to check completion status".to_string(),
        )
    })?;

    let Some(state) = current_state else {
        return Err((StatusCode::NOT_FOUND, "Subtask not found".to_string()));
    };

    let parent_status: String = state.get("status");
    let is_completed: i64 = state.get("is_completed");

    if parent_status == "done" && is_completed == 1 {
        return Err((
            StatusCode::CONFLICT,
            "Cannot reopen a subtask when its parent task is completed".to_string(),
        ));
    }

    // Step 4: Toggle completion status
    let result = sqlx::query(
        "UPDATE subtasks
         SET is_completed = CASE
             WHEN is_completed = 1 THEN 0
             ELSE 1
         END
         WHERE id = ?",
    )
    .bind(subtask_id)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to update subtask".to_string(),
        )
    })?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Subtask not found".to_string()));
    }

    // Step 5: Retrieve updated subtask
    let row = sqlx::query(
        "SELECT id, task_id, title, is_completed
         FROM subtasks
         WHERE id = ?",
    )
    .bind(subtask_id)
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve subtask".to_string(),
        )
    })?;

    let subtask = Subtask {
        id: row.get("id"),
        task_id: row.get("task_id"),
        title: row.get("title"),
        is_completed: row.get::<i64, _>("is_completed") == 1,
    };

    Ok(Json(subtask))
}

// Register routes
pub fn subtask_routes() -> Router<SqlitePool> {
    Router::new()
        .route(
            "/api/tasks/{task_id}/subtasks",
            post(create_subtask).get(get_subtasks),
        )
        .route(
            "/api/subtasks/{subtask_id}/complete",
            patch(complete_subtask),
        )
}
