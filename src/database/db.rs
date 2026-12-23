use rusqlite::{Connection, Result};

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            role TEXT NOT NULL CHECK(role IN ('admin', 'user')),
            assigned_table_id INTEGER,
            assigned_seat_id INTEGER
        );

        CREATE TABLE IF NOT EXISTS rooms (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS tables_list (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            room_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            FOREIGN KEY(room_id) REFERENCES rooms(id)
        );

        CREATE TABLE IF NOT EXISTS seats (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            table_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            FOREIGN KEY(table_id) REFERENCES tables_list(id)
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            room_id INTEGER NOT NULL,
            table_id INTEGER,
            seat_id INTEGER,
            title TEXT NOT NULL,
            description TEXT,
            status TEXT NOT NULL DEFAULT 'To do',
            FOREIGN KEY(room_id) REFERENCES rooms(id),
            FOREIGN KEY(table_id) REFERENCES tables_list(id),
            FOREIGN KEY(seat_id) REFERENCES seats(id)
        );

        CREATE TABLE IF NOT EXISTS subtasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            task_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY(task_id) REFERENCES tasks(id)
        );
        ",
    )?;

    // Support databases created using the earlier schema.
    let mut stmt = conn.prepare("PRAGMA table_info(users)")?;
    let columns: Vec<String> = stmt
        .query_map([], |row| row.get(1))?
        .collect::<Result<Vec<String>>>()?;

    if !columns.iter().any(|c| c == "assigned_table_id") {
        conn.execute("ALTER TABLE users ADD COLUMN assigned_table_id INTEGER", [])?;
    }

    if !columns.iter().any(|c| c == "assigned_seat_id") {
        conn.execute("ALTER TABLE users ADD COLUMN assigned_seat_id INTEGER", [])?;
    }

    // Add sample accounts.
    conn.execute(
        "INSERT OR IGNORE INTO users (id, name, role)
         VALUES (1, 'Admin', 'admin')",
        [],
    )?;

    conn.execute(
        "INSERT OR IGNORE INTO users
         (id, name, role, assigned_table_id, assigned_seat_id)
         VALUES (2, 'Regular User', 'user', 1, 1)",
        [],
    )?;

    println!("Database initialized successfully!");

    Ok(())
}
