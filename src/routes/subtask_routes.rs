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
pub struct CreateSubtask {
    pub task_id: i32,
    pub title: String,
}

#[derive(Deserialize)]
pub struct UpdateSubtask {
    pub completed: bool,
}

pub fn subtask_routes() -> Router<AppState> {
    Router::new()
        .route("/subtasks", post(create_subtask))
        .route("/subtasks", get(get_subtasks))
        .route("/subtasks/{id}", put(update_subtask))
}

async fn create_subtask(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateSubtask>,
) -> Json<serde_json::Value> {
    let user_id = match headers
        .get("X-User-Id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i32>().ok())
    {
        Some(id) => id,
        None => {
            return Json(serde_json::json!({
                "success": false,
                "message": "User ID header is required"
            }));
        }
    };

    if payload.title.trim().is_empty() {
        return Json(serde_json::json!({
            "success": false,
            "message": "Subtask title cannot be empty"
        }));
    }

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
            "message": "Only admin can create subtasks"
        }));
    }

    let result = conn.execute(
        "INSERT INTO subtasks (task_id, title) VALUES (?1, ?2)",
        params![payload.task_id, payload.title.trim()],
    );

    Json(serde_json::json!({
        "success": result.is_ok(),
        "message": if result.is_ok() {
            "Subtask created successfully"
        } else {
            "Failed to create subtask. Check that the task exists."
        }
    }))
}

async fn get_subtasks(State(state): State<AppState>) -> Json<serde_json::Value> {
    let conn = state.conn.lock().unwrap();

    let mut stmt = conn
        .prepare("SELECT id, task_id, title, completed FROM subtasks")
        .unwrap();

    let rows = stmt
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, i32>(0)?,
                "task_id": row.get::<_, i32>(1)?,
                "title": row.get::<_, String>(2)?,
                "completed": row.get::<_, i32>(3)? == 1
            }))
        })
        .unwrap();

    let mut subtasks = Vec::new();

    for row in rows {
        subtasks.push(row.unwrap());
    }

    Json(serde_json::json!({
        "success": true,
        "subtasks": subtasks
    }))
}

async fn update_subtask(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateSubtask>,
) -> Json<serde_json::Value> {
    let user_id = match headers
        .get("X-User-Id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i32>().ok())
    {
        Some(id) => id,
        None => {
            return Json(serde_json::json!({
                "success": false,
                "message": "User ID header is required"
            }));
        }
    };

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

    let (role, assigned_table, assigned_seat) = match user {
        Some(user) => user,
        None => {
            return Json(serde_json::json!({
                "success": false,
                "message": "User not found"
            }));
        }
    };

    let task_assignment: Option<(Option<i32>, Option<i32>)> = conn
        .query_row(
            "SELECT tasks.table_id, tasks.seat_id
             FROM subtasks
             JOIN tasks ON subtasks.task_id = tasks.id
             WHERE subtasks.id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .unwrap_or(None);

    let (task_table, task_seat) = match task_assignment {
        Some(assignment) => assignment,
        None => {
            return Json(serde_json::json!({
                "success": false,
                "message": "Subtask not found"
            }));
        }
    };

    let is_admin = role == "admin";

    let is_assigned = task_table.is_some_and(|table| Some(table) == assigned_table)
        || task_seat.is_some_and(|seat| Some(seat) == assigned_seat);

    if !is_admin && !is_assigned {
        return Json(serde_json::json!({
            "success": false,
            "message": "You are not allowed to update this subtask"
        }));
    }

    let result = conn.execute(
        "UPDATE subtasks SET completed = ?1 WHERE id = ?2",
        params![payload.completed as i32, id],
    );

    Json(serde_json::json!({
        "success": result.is_ok(),
        "message": if result.is_ok() {
            "Subtask updated successfully"
        } else {
            "Failed to update subtask"
        }
    }))
}
