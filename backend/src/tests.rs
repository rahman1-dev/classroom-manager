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

    let filename = std::env::temp_dir()
        .join(format!("classroom_test_{}_{}.db", std::process::id(), id));

    let pool = db::init_db_with_filename(
        filename.to_str().unwrap()
    )
    .await
    .unwrap();

    let app = build_app(pool.clone());

    (pool, app)
}

// Test 1: Admin can create a task.
#[tokio::test]
async fn admin_can_create_task() {
    let (pool, app) = setup().await;

    let admin_id: i64 = sqlx::query_scalar(
        "SELECT id FROM users WHERE username = 'admin'"
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let room_id: i64 = sqlx::query_scalar(
        "SELECT id FROM rooms LIMIT 1"
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let table_id: i64 = sqlx::query_scalar(
        "SELECT id FROM room_tables WHERE room_id = ? LIMIT 1"
    )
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

    let user_id: i64 = sqlx::query_scalar(
        "SELECT id FROM users WHERE username = 'rahman'"
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let room_id: i64 = sqlx::query_scalar(
        "SELECT id FROM rooms LIMIT 1"
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let table_id: i64 = sqlx::query_scalar(
        "SELECT id FROM room_tables WHERE room_id = ? LIMIT 1"
    )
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

    let admin_id: i64 = sqlx::query_scalar(
        "SELECT id FROM users WHERE username = 'admin'"
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let task_id: i64 = sqlx::query_scalar(
        "SELECT id FROM tasks LIMIT 1"
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    // Add an incomplete subtask.
    sqlx::query(
        "INSERT INTO subtasks (task_id, title, is_completed)
         VALUES (?, 'Pending subtask', 0)"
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