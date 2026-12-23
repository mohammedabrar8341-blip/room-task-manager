use axum::{
    Json, Router,
    extract::{Path, State},
    http::HeaderMap,
    routing::{get, post, put},
};
use rusqlite::{OptionalExtension, params};
use serde::Deserialize;

use crate::AppState;

#[derive(Deserialize)]
pub struct CreateTask {
    pub room_id: i32,
    pub table_id: Option<i32>,
    pub seat_id: Option<i32>,
    pub title: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct UpdateTaskStatus {
    pub status: String,
}

pub fn task_routes() -> Router<AppState> {
    Router::new()
        .route("/tasks", post(create_task))
        .route("/tasks", get(get_tasks))
        .route("/tasks/{id}/status", put(update_task_status))
}

fn get_user_id(headers: &HeaderMap) -> Option<i32> {
    headers.get("X-User-Id")?.to_str().ok()?.parse().ok()
}

async fn create_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateTask>,
) -> Json<serde_json::Value> {
    let Some(user_id) = get_user_id(&headers) else {
        return Json(serde_json::json!({
            "success": false,
            "message": "User ID header is required"
        }));
    };

    let conn = state.conn.lock().unwrap();

    let role: Option<String> = conn
        .query_row(
            "SELECT role FROM users WHERE id = ?1",
            params![user_id],
            |row| row.get(0),
        )
        .optional()
        .unwrap_or(None);

    if role.as_deref() != Some("admin") {
        return Json(serde_json::json!({
            "success": false,
            "message": "Only admin can create tasks"
        }));
    }

    if payload.title.trim().is_empty() {
        return Json(serde_json::json!({
            "success": false,
            "message": "Task title cannot be empty"
        }));
    }

    if payload.table_id.is_some() == payload.seat_id.is_some() {
        return Json(serde_json::json!({
            "success": false,
            "message": "Assign the task to either a table or a seat"
        }));
    }

    let result = conn.execute(
        "INSERT INTO tasks
        (room_id, table_id, seat_id, title, description)
        VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            payload.room_id,
            payload.table_id,
            payload.seat_id,
            payload.title.trim(),
            payload.description
        ],
    );

    Json(serde_json::json!({
        "success": result.is_ok(),
        "message": if result.is_ok() {
            "Task created successfully"
        } else {
            "Failed to create task"
        }
    }))
}

async fn get_tasks(State(state): State<AppState>) -> Json<serde_json::Value> {
    let conn = state.conn.lock().unwrap();

    let mut stmt = conn
        .prepare(
            "SELECT id, room_id, table_id, seat_id,
                title, description, status FROM tasks",
        )
        .unwrap();

    let tasks = stmt
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, i32>(0)?,
                "room_id": row.get::<_, i32>(1)?,
                "table_id": row.get::<_, Option<i32>>(2)?,
                "seat_id": row.get::<_, Option<i32>>(3)?,
                "title": row.get::<_, String>(4)?,
                "description": row.get::<_, Option<String>>(5)?,
                "status": row.get::<_, String>(6)?
            }))
        })
        .unwrap();

    let mut result = Vec::new();

    for task in tasks {
        result.push(task.unwrap());
    }

    Json(serde_json::json!({
        "success": true,
        "tasks": result
    }))
}

async fn update_task_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateTaskStatus>,
) -> Json<serde_json::Value> {
    let Some(user_id) = get_user_id(&headers) else {
        return Json(serde_json::json!({
            "success": false,
            "message": "User ID header is required"
        }));
    };

    if !["To do", "In progress", "Done"].contains(&payload.status.as_str()) {
        return Json(serde_json::json!({
            "success": false,
            "message": "Invalid status"
        }));
    }

    let conn = state.conn.lock().unwrap();

    let user: Option<(String, Option<i32>, Option<i32>)> = conn
        .query_row(
            "SELECT role, assigned_table_id, assigned_seat_id
         FROM users WHERE id = ?1",
            params![user_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .unwrap_or(None);

    let Some((role, assigned_table, assigned_seat)) = user else {
        return Json(serde_json::json!({
            "success": false,
            "message": "User not found"
        }));
    };

    let task: Option<(Option<i32>, Option<i32>)> = conn
        .query_row(
            "SELECT table_id, seat_id FROM tasks WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .unwrap_or(None);

    let Some((table_id, seat_id)) = task else {
        return Json(serde_json::json!({
            "success": false,
            "message": "Task not found"
        }));
    };

    let allowed = role == "admin"
        || (table_id.is_some() && table_id == assigned_table)
        || (seat_id.is_some() && seat_id == assigned_seat);

    if !allowed {
        return Json(serde_json::json!({
            "success": false,
            "message": "You are not allowed to update this task"
        }));
    }

    // A task cannot be marked Done while subtasks remain incomplete.
    if payload.status == "Done" {
        let has_incomplete_subtasks: bool = conn
            .query_row(
                "SELECT EXISTS(
                SELECT 1 FROM subtasks
                WHERE task_id = ?1 AND completed = 0
            )",
                params![id],
                |row| row.get(0),
            )
            .unwrap_or(true);

        if has_incomplete_subtasks {
            return Json(serde_json::json!({
                "success": false,
                "message": "Complete all subtasks before marking this task as Done"
            }));
        }
    }

    let result = conn.execute(
        "UPDATE tasks SET status = ?1 WHERE id = ?2",
        params![payload.status, id],
    );

    let success = result.is_ok_and(|count| count > 0);

    Json(serde_json::json!({
        "success": success,
        "message": if success {
            "Task status updated successfully"
        } else {
            "Failed to update task status"
        }
    }))
}
