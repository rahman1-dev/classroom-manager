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
pub struct CreateTask {
    room_id: i64,
    table_id: Option<i64>,
    seat_id: Option<i64>,
    title: String,
    description: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateTaskStatus {
    status: String,
}

#[derive(Deserialize)]
pub struct UpdateTask {
    title: String,
    description: Option<String>,
}

#[derive(Serialize)]
pub struct Task {
    id: i64,
    room_id: i64,
    table_id: Option<i64>,
    seat_id: Option<i64>,
    title: String,
    description: Option<String>,
    status: String,
}

// POST /api/tasks
// Only administrators can create tasks.
async fn create_task(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), (StatusCode, String)> {
    // Step 1: Authenticate user
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    // Step 2: Check admin permission
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can create tasks".to_string(),
        ));
    }

    let title = payload.title.trim();

    // Step 3: Validate input
    if payload.room_id <= 0 || title.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid room ID or task title".to_string(),
        ));
    }

    // A task must belong to either a table or a seat.
    if payload.table_id.is_some() == payload.seat_id.is_some() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Assign the task to either a table or a seat".to_string(),
        ));
    }

    // Step 4: Verify assignment belongs to selected room.
    let assignment_exists = if let Some(table_id) = payload.table_id {
        sqlx::query(
            "SELECT id FROM room_tables
             WHERE id = ? AND room_id = ?",
        )
        .bind(table_id)
        .bind(payload.room_id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error".to_string(),
            )
        })?
        .is_some()
    } else if let Some(seat_id) = payload.seat_id {
        sqlx::query(
            "SELECT seats.id
             FROM seats
             JOIN room_tables
             ON seats.table_id = room_tables.id
             WHERE seats.id = ? AND room_tables.room_id = ?",
        )
        .bind(seat_id)
        .bind(payload.room_id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error".to_string(),
            )
        })?
        .is_some()
    } else {
        false
    };

    if !assignment_exists {
        return Err((
            StatusCode::BAD_REQUEST,
            "Room or task assignment does not exist".to_string(),
        ));
    }

    // Step 5: Insert task into database.
    let result = sqlx::query(
        "INSERT INTO tasks
         (room_id, table_id, seat_id, title, description)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(payload.room_id)
    .bind(payload.table_id)
    .bind(payload.seat_id)
    .bind(title)
    .bind(&payload.description)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create task".to_string(),
        )
    })?;

    // Step 6: Retrieve created task.
    let row = sqlx::query(
        "SELECT id, room_id, table_id, seat_id,
                title, description, status
         FROM tasks
         WHERE id = ?",
    )
    .bind(result.last_insert_rowid())
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve task".to_string(),
        )
    })?;

    let task = Task {
        id: row.get("id"),
        room_id: row.get("room_id"),
        table_id: row.get("table_id"),
        seat_id: row.get("seat_id"),
        title: row.get("title"),
        description: row.get("description"),
        status: row.get("status"),
    };

    Ok((StatusCode::CREATED, Json(task)))
}

// GET /api/tasks
// Admins can view all tasks.
// Regular users can view their assigned tasks.
async fn get_tasks(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
) -> Result<Json<Vec<Task>>, StatusCode> {
    // 1. Authenticate user
    let user = get_current_user(&headers, &pool).await?;

    // 2. Retrieve relevant tasks
    let rows = sqlx::query(
        "
        SELECT id, room_id, table_id, seat_id,
               title, description, status
        FROM tasks
        WHERE
            ? = 'admin'
            OR seat_id = ?
            OR table_id = ?
            OR (
                ? IS NOT NULL
                AND table_id = (
                    SELECT table_id
                    FROM seats
                    WHERE id = ?
                )
            )
        ORDER BY id
        ",
    )
    .bind(&user.role)
    .bind(user.seat_id)
    .bind(user.table_id)
    .bind(user.seat_id)
    .bind(user.seat_id)
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 3. Convert database records into Task objects
    let tasks = rows
        .iter()
        .map(|row| Task {
            id: row.get("id"),
            room_id: row.get("room_id"),
            table_id: row.get("table_id"),
            seat_id: row.get("seat_id"),
            title: row.get("title"),
            description: row.get("description"),
            status: row.get("status"),
        })
        .collect();

    Ok(Json(tasks))
}

// PATCH /api/tasks/:task_id/status
// Users can update only their assigned tasks.
async fn update_task_status(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Path(task_id): Path<i64>,
    Json(payload): Json<UpdateTaskStatus>,
) -> Result<Json<Task>, (StatusCode, String)> {
    // Step 1: Authenticate user
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    // Step 2: Validate task ID
    if task_id <= 0 {
        return Err((StatusCode::BAD_REQUEST, "Invalid task ID".to_string()));
    }

    // Step 3: Validate status
    let status = payload.status.trim();

    if !["todo", "in_progress", "done"].contains(&status) {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid task status. Use todo, in_progress or done.".to_string(),
        ));
    }

    // Step 4: Check whether task exists
    let task_exists = sqlx::query("SELECT id FROM tasks WHERE id = ?")
        .bind(task_id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error".to_string(),
            )
        })?
        .is_some();

    if !task_exists {
        return Err((StatusCode::NOT_FOUND, "Task not found".to_string()));
    }

    // Step 5: Check task assignment permissions
    let has_permission = sqlx::query(
        "SELECT id FROM tasks
         WHERE id = ?
         AND (
             ? = 'admin'
             OR seat_id = ?
             OR table_id = ?
             OR table_id = (
                 SELECT table_id
                 FROM seats
                 WHERE id = ?
             )
         )",
    )
    .bind(task_id)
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
            "You are not allowed to update this task".to_string(),
        ));
    }

    // Step 6: Check subtask completion before completing the task.
    if status == "done" {
        let incomplete_subtasks: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
         FROM subtasks
         WHERE task_id = ? AND is_completed = 0",
        )
        .bind(task_id)
        .fetch_one(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to check subtasks".to_string(),
            )
        })?;

        if incomplete_subtasks > 0 {
            return Err((
                StatusCode::BAD_REQUEST,
                format!(
                    "Complete all {} pending subtasks before marking this task as done.",
                    incomplete_subtasks
                ),
            ));
        }
    }

    // Step 6: Update task status
    sqlx::query(
        "UPDATE tasks
         SET status = ?
         WHERE id = ?",
    )
    .bind(status)
    .bind(task_id)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to update task status".to_string(),
        )
    })?;

    // Step 7: Retrieve updated task
    let row = sqlx::query(
        "SELECT id, room_id, table_id, seat_id,
                title, description, status
         FROM tasks
         WHERE id = ?",
    )
    .bind(task_id)
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve updated task".to_string(),
        )
    })?;

    let task = Task {
        id: row.get("id"),
        room_id: row.get("room_id"),
        table_id: row.get("table_id"),
        seat_id: row.get("seat_id"),
        title: row.get("title"),
        description: row.get("description"),
        status: row.get("status"),
    };

    Ok(Json(task))
}

// PATCH /api/tasks/:task_id
// Only administrators can edit tasks.
async fn update_task(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Path(task_id): Path<i64>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, (StatusCode, String)> {
    // Step 1: Authenticate user
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    // Step 2: Admin permission
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can edit tasks".to_string(),
        ));
    }

    // Step 3: Validate input
    let title = payload.title.trim();

    if task_id <= 0 || title.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid task ID or title".to_string(),
        ));
    }

    // Step 4: Check whether task exists
    let exists = sqlx::query("SELECT id FROM tasks WHERE id = ?")
        .bind(task_id)
        .fetch_optional(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error".to_string(),
            )
        })?
        .is_some();

    if !exists {
        return Err((StatusCode::NOT_FOUND, "Task not found".to_string()));
    }

    // Step 5: Update task
    sqlx::query(
        "UPDATE tasks
         SET title = ?, description = ?
         WHERE id = ?",
    )
    .bind(title)
    .bind(&payload.description)
    .bind(task_id)
    .execute(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to update task".to_string(),
        )
    })?;

    // Step 6: Retrieve updated task
    let row = sqlx::query(
        "SELECT id, room_id, table_id, seat_id,
                title, description, status
         FROM tasks
         WHERE id = ?",
    )
    .bind(task_id)
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve updated task".to_string(),
        )
    })?;

    let task = Task {
        id: row.get("id"),
        room_id: row.get("room_id"),
        table_id: row.get("table_id"),
        seat_id: row.get("seat_id"),
        title: row.get("title"),
        description: row.get("description"),
        status: row.get("status"),
    };

    Ok(Json(task))
}

// DELETE /api/tasks/:task_id
// Only administrators can delete tasks.
async fn delete_task(
    State(pool): State<SqlitePool>,
    headers: HeaderMap,
    Path(task_id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    // Step 1: Authenticate user
    let user = get_current_user(&headers, &pool)
        .await
        .map_err(|status| (status, "Authentication required".to_string()))?;

    // Step 2: Admin permission
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            "Only administrators can delete tasks".to_string(),
        ));
    }

    // Step 3: Validate task ID
    if task_id <= 0 {
        return Err((StatusCode::BAD_REQUEST, "Invalid task ID".to_string()));
    }

    // Step 4: Delete task
    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(task_id)
        .execute(&pool)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete task".to_string(),
            )
        })?;

    // Step 5: Check whether task existed
    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Task not found".to_string()));
    }

    Ok(StatusCode::NO_CONTENT)
}

// Register task routes.
pub fn task_routes() -> Router<SqlitePool> {
    Router::new()
        .route("/api/tasks", post(create_task).get(get_tasks))
        .route("/api/tasks/{task_id}/status", patch(update_task_status))
        .route(
            "/api/tasks/{task_id}",
            patch(update_task).delete(delete_task),
        )
}
