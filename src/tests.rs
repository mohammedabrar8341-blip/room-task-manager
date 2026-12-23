use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

use crate::{AppState, database::db, routes};

fn create_test_app() -> Router {
    let conn = Connection::open_in_memory().unwrap();

    db::init_db(&conn).unwrap();

    // Create sample room, table, task and incomplete subtask.
    conn.execute("INSERT INTO rooms (id, name) VALUES (1, 'Test Room')", [])
        .unwrap();

    conn.execute(
        "INSERT INTO tables_list (id, room_id, name)
         VALUES (1, 1, 'Test Table')",
        [],
    )
    .unwrap();

    conn.execute(
        "INSERT INTO tasks
         (id, room_id, table_id, title, description)
         VALUES (1, 1, 1, 'Test Task', 'Testing task completion')",
        [],
    )
    .unwrap();

    conn.execute(
        "INSERT INTO subtasks (id, task_id, title, completed)
         VALUES (1, 1, 'Incomplete Subtask', 0)",
        [],
    )
    .unwrap();

    let state = AppState {
        conn: Arc::new(Mutex::new(conn)),
    };

    Router::new()
        .nest("/api", routes::room_routes::room_routes())
        .nest("/api", routes::table_routes::table_routes())
        .nest("/api", routes::seat_routes::seat_routes())
        .nest("/api", routes::task_routes::task_routes())
        .nest("/api", routes::subtask_routes::subtask_routes())
        .with_state(state)
}

#[tokio::test]
async fn admin_can_create_room() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/rooms")
                .header("Content-Type", "application/json")
                .header("X-User-Id", "1")
                .body(Body::from(r#"{"name":"New Room"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let result: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(result["success"], true);
}

#[tokio::test]
async fn regular_user_cannot_create_room() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/rooms")
                .header("Content-Type", "application/json")
                .header("X-User-Id", "2")
                .body(Body::from(r#"{"name":"Unauthorized Room"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let result: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(result["success"], false);
}

#[tokio::test]
async fn task_cannot_be_done_with_incomplete_subtasks() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/tasks/1/status")
                .header("Content-Type", "application/json")
                .header("X-User-Id", "1")
                .body(Body::from(r#"{"status":"Done"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let result: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(result["success"], false);
}
