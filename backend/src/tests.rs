use super::{build_app, db};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use sqlx::SqlitePool;
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

static NEXT_DB_ID: AtomicUsize = AtomicUsize::new(0);

// Create a fresh database and application for each test.
async fn setup() -> (SqlitePool, axum::Router) {
    let id = NEXT_DB_ID.fetch_add(1, Ordering::Relaxed);

    let filename =
        std::env::temp_dir().join(format!("classroom_test_{}_{}.db", std::process::id(), id));

    let pool = db::init_db_with_filename(filename.to_str().unwrap())
        .await
        .unwrap();

    let app = build_app(pool.clone());

    (pool, app)
}

// Test 1: Admin can create a task.
#[tokio::test]
async fn admin_can_create_task() {
    let (pool, app) = setup().await;

    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let room_id: i64 = sqlx::query_scalar("SELECT id FROM rooms LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    let table_id: i64 = sqlx::query_scalar("SELECT id FROM room_tables WHERE room_id = ? LIMIT 1")
        .bind(room_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let body = serde_json::json!({
        "room_id": room_id,
        "table_id": table_id,
        "seat_id": null,
        "title": "Automated Test Task",
        "description": "Testing task creation"
    });

    let request = Request::builder()
        .method("POST")
        .uri("/api/tasks")
        .header("content-type", "application/json")
        .header("x-user-id", admin_id.to_string())
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
}

// Test 2: Regular users cannot create tasks.
#[tokio::test]
async fn regular_user_cannot_create_task() {
    let (pool, app) = setup().await;

    let user_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'rahman'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let room_id: i64 = sqlx::query_scalar("SELECT id FROM rooms LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    let table_id: i64 = sqlx::query_scalar("SELECT id FROM room_tables WHERE room_id = ? LIMIT 1")
        .bind(room_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let body = serde_json::json!({
        "room_id": room_id,
        "table_id": table_id,
        "seat_id": null,
        "title": "Unauthorized Task",
        "description": "A regular user should not create this"
    });

    let request = Request::builder()
        .method("POST")
        .uri("/api/tasks")
        .header("content-type", "application/json")
        .header("x-user-id", user_id.to_string())
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

// Test 3: A task cannot be completed while subtasks are incomplete.
#[tokio::test]
async fn task_cannot_be_completed_with_incomplete_subtasks() {
    let (pool, app) = setup().await;

    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let task_id: i64 = sqlx::query_scalar("SELECT id FROM tasks LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    // Add an incomplete subtask.
    sqlx::query(
        "INSERT INTO subtasks (task_id, title, is_completed)
         VALUES (?, 'Pending subtask', 0)",
    )
    .bind(task_id)
    .execute(&pool)
    .await
    .unwrap();

    let body = serde_json::json!({
        "status": "done"
    });

    let request = Request::builder()
        .method("PATCH")
        .uri(format!("/api/tasks/{}/status", task_id))
        .header("content-type", "application/json")
        .header("x-user-id", admin_id.to_string())
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// Test 4: Cannot add a subtask to a completed task.
#[tokio::test]
async fn cannot_add_subtask_to_completed_task() {
    let (pool, app) = setup().await;

    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let task_id: i64 = sqlx::query_scalar("SELECT id FROM tasks LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    // Mark the parent task as completed.
    sqlx::query("UPDATE tasks SET status = 'done' WHERE id = ?")
        .bind(task_id)
        .execute(&pool)
        .await
        .unwrap();

    let body = serde_json::json!({
        "title": "New subtask"
    });

    let request = Request::builder()
        .method("POST")
        .uri(format!("/api/tasks/{}/subtasks", task_id))
        .header("content-type", "application/json")
        .header("x-user-id", admin_id.to_string())
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::CONFLICT);
}

// Test 5: Cannot reopen a completed subtask when its parent is Done.
#[tokio::test]
async fn cannot_reopen_subtask_when_parent_is_done() {
    let (pool, app) = setup().await;

    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let task_id: i64 = sqlx::query_scalar("SELECT id FROM tasks LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    // Create a completed subtask.
    let subtask_id: i64 = sqlx::query(
        "INSERT INTO subtasks (task_id, title, is_completed)
         VALUES (?, 'Completed subtask', 1)",
    )
    .bind(task_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_rowid();

    // Mark the parent task as completed.
    sqlx::query("UPDATE tasks SET status = 'done' WHERE id = ?")
        .bind(task_id)
        .execute(&pool)
        .await
        .unwrap();

    let request = Request::builder()
        .method("PATCH")
        .uri(format!("/api/subtasks/{}/complete", subtask_id))
        .header("x-user-id", admin_id.to_string())
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::CONFLICT);
}

// Test 6: Regular users cannot update tasks assigned to another table.
#[tokio::test]
async fn regular_user_cannot_update_unassigned_task() {
    let (pool, app) = setup().await;

    let user_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = 'rahman'")
        .fetch_one(&pool)
        .await
        .unwrap();

    let room_id: i64 = sqlx::query_scalar("SELECT id FROM rooms LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    // Find a table other than the user's assigned table.
    let table_id: i64 = sqlx::query_scalar(
        "SELECT id FROM room_tables
         WHERE room_id = ?
         AND id != (
             SELECT table_id FROM seats
             WHERE id = (
                 SELECT seat_id FROM users WHERE id = ?
             )
         )
         LIMIT 1",
    )
    .bind(room_id)
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    // Create a task assigned to that other table.
    let task_id: i64 = sqlx::query(
        "INSERT INTO tasks
         (room_id, table_id, title, description, status)
         VALUES (?, ?, 'Other Table Task', 'Permission test', 'todo')",
    )
    .bind(room_id)
    .bind(table_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_rowid();

    let body = serde_json::json!({
        "status": "done"
    });

    let request = Request::builder()
        .method("PATCH")
        .uri(format!("/api/tasks/{}/status", task_id))
        .header("content-type", "application/json")
        .header("x-user-id", user_id.to_string())
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

// Test 7: Database rejects task assignments from another room.
#[tokio::test]
async fn database_rejects_task_assignment_from_another_room() {
    let (pool, _app) = setup().await;

    // Get the existing room and table.
    let room_a: i64 = sqlx::query_scalar("SELECT id FROM rooms LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    let table_a: i64 = sqlx::query_scalar("SELECT id FROM room_tables WHERE room_id = ? LIMIT 1")
        .bind(room_a)
        .fetch_one(&pool)
        .await
        .unwrap();

    // Create another room.
    let room_b: i64 = sqlx::query("INSERT INTO rooms (name) VALUES ('Test Room B')")
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_rowid();

    // Create a table and seat in Room B.
    let table_b: i64 = sqlx::query(
        "INSERT INTO room_tables (room_id, name)
         VALUES (?, 'Test Table B')",
    )
    .bind(room_b)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_rowid();

    let seat_b: i64 = sqlx::query(
        "INSERT INTO seats (table_id, name)
         VALUES (?, 'Test Seat B')",
    )
    .bind(table_b)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_rowid();

    // Attempt 1: Assign Room A task to Room B's table.
    let table_result = sqlx::query(
        "INSERT INTO tasks
         (room_id, table_id, title)
         VALUES (?, ?, 'Invalid Table Assignment')",
    )
    .bind(room_a)
    .bind(table_b)
    .execute(&pool)
    .await;

    assert!(table_result.is_err());

    // Attempt 2: Assign Room A task to Room B's seat.
    let seat_result = sqlx::query(
        "INSERT INTO tasks
         (room_id, seat_id, title)
         VALUES (?, ?, 'Invalid Seat Assignment')",
    )
    .bind(room_a)
    .bind(seat_b)
    .execute(&pool)
    .await;

    assert!(seat_result.is_err());

    // Confirm valid Room A assignment still works.
    let valid_result = sqlx::query(
        "INSERT INTO tasks
         (room_id, table_id, title)
         VALUES (?, ?, 'Valid Assignment')",
    )
    .bind(room_a)
    .bind(table_a)
    .execute(&pool)
    .await;

    assert!(valid_result.is_ok());
}

// Test 8: Database rejects invalid task reassignment.
#[tokio::test]
async fn database_rejects_invalid_task_reassignment() {
    let (pool, _app) = setup().await;

    let room_a: i64 = sqlx::query_scalar("SELECT id FROM rooms LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();

    let table_a: i64 = sqlx::query_scalar("SELECT id FROM room_tables WHERE room_id = ? LIMIT 1")
        .bind(room_a)
        .fetch_one(&pool)
        .await
        .unwrap();

    let room_b: i64 = sqlx::query("INSERT INTO rooms (name) VALUES ('Update Test Room')")
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_rowid();

    let table_b: i64 = sqlx::query(
        "INSERT INTO room_tables (room_id, name)
         VALUES (?, 'Update Test Table')",
    )
    .bind(room_b)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_rowid();

    // Create a valid task in Room A.
    let task_id: i64 = sqlx::query(
        "INSERT INTO tasks (room_id, table_id, title)
         VALUES (?, ?, 'Reassignment Test')",
    )
    .bind(room_a)
    .bind(table_a)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_rowid();

    // Attempt to assign the task to Room B's table.
    let result = sqlx::query("UPDATE tasks SET table_id = ? WHERE id = ?")
        .bind(table_b)
        .bind(task_id)
        .execute(&pool)
        .await;

    assert!(result.is_err());

    // Confirm the original assignment remains unchanged.
    let current_table: i64 = sqlx::query_scalar("SELECT table_id FROM tasks WHERE id = ?")
        .bind(task_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(current_table, table_a);
}
