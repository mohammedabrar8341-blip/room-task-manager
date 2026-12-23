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
pub struct CreateRoom {
    pub name: String,
}

pub fn room_routes() -> Router<AppState> {
    Router::new()
        .route("/rooms", post(create_room))
        .route("/rooms", get(get_rooms))
}

async fn create_room(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateRoom>,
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
            "message": "Room name cannot be empty"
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
            "message": "Only admin can create rooms"
        }));
    }

    let result = conn.execute(
        "INSERT INTO rooms (name) VALUES (?1)",
        params![payload.name.trim()],
    );

    Json(serde_json::json!({
        "success": result.is_ok(),
        "message": if result.is_ok() {
            "Room created successfully"
        } else {
            "Failed to create room"
        }
    }))
}

async fn get_rooms(State(state): State<AppState>) -> Json<serde_json::Value> {
    let conn = state.conn.lock().unwrap();

    let mut stmt = conn.prepare("SELECT id, name FROM rooms").unwrap();

    let rooms = stmt
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, i32>(0)?,
                "name": row.get::<_, String>(1)?
            }))
        })
        .unwrap();

    let mut result = Vec::new();

    for room in rooms {
        result.push(room.unwrap());
    }

    Json(serde_json::json!({
        "success": true,
        "rooms": result
    }))
}
