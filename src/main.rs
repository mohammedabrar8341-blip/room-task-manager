#[cfg(test)]
mod tests;

mod database {
    pub mod db;
}

mod routes {
    pub mod room_routes;
    pub mod seat_routes;
    pub mod subtask_routes;
    pub mod table_routes;
    pub mod task_routes;
}

mod seed;

use axum::Router;
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub conn: Arc<Mutex<Connection>>,
}

#[tokio::main]
async fn main() {
    let conn = Connection::open("app.db").expect("Failed to open database");

    database::db::init_db(&conn).expect("Failed to initialize database");

    // Run seed command when requested.
    let args: Vec<String> = std::env::args().collect();

    if args.get(1).map(String::as_str) == Some("seed") {
        seed::seed_db(&conn).expect("Failed to seed database");

        return;
    }

    let state = AppState {
        conn: Arc::new(Mutex::new(conn)),
    };

    let app = Router::new()
        .nest("/api", routes::room_routes::room_routes())
        .nest("/api", routes::table_routes::table_routes())
        .nest("/api", routes::seat_routes::seat_routes())
        .nest("/api", routes::task_routes::task_routes())
        .nest("/api", routes::subtask_routes::subtask_routes())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:5001").await.unwrap();

    println!("Server running at http://127.0.0.1:5001");

    axum::serve(listener, app).await.unwrap();
}
