use axum::{
    Json, Router,
    extract::State,
    http::HeaderMap,
    routing::{get, post},
};
use rusqlite::{OptionalExtension, params};
use serde::Deserialize;

use crate::AppState;

#[derive(Deserialize)]
pub struct CreateTable {
    pub room_id: i32,
    pub name: String,
}

pub fn table_routes() -> Router<AppState> {
    Router::new()
        .route("/tables", post(create_table))
        .route("/tables", get(get_tables))
}

async fn create_table(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateTable>,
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

    if payload.name.trim().is_empty() {
        return Json(serde_json::json!({
            "success": false,
            "message": "Table name cannot be empty"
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
            "message": "Only admin can create tables"
        }));
    }

    let result = conn.execute(
        "INSERT INTO tables_list (room_id, name) VALUES (?1, ?2)",
        params![payload.room_id, payload.name.trim()],
    );

    Json(serde_json::json!({
        "success": result.is_ok(),
        "message": if result.is_ok() {
            "Table created successfully"
        } else {
            "Failed to create table. Check that the room exists."
        }
    }))
}

async fn get_tables(State(state): State<AppState>) -> Json<serde_json::Value> {
    let conn = state.conn.lock().unwrap();

    let mut stmt = conn
        .prepare("SELECT id, room_id, name FROM tables_list")
        .unwrap();

    let tables = stmt
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, i32>(0)?,
                "room_id": row.get::<_, i32>(1)?,
                "name": row.get::<_, String>(2)?
            }))
        })
        .unwrap();

    let mut result = Vec::new();

    for table in tables {
        result.push(table.unwrap());
    }

    Json(serde_json::json!({
        "success": true,
        "tables": result
    }))
}
