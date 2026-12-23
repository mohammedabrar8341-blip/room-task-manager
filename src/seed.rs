use rusqlite::{Connection, Result};

pub fn seed_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        INSERT OR IGNORE INTO rooms (id, name)
        VALUES
            (1, 'Main Office'),
            (2, 'Meeting Room');

        INSERT OR IGNORE INTO tables_list (id, room_id, name)
        VALUES
            (1, 1, 'Table 1'),
            (2, 1, 'Table 2');

        INSERT OR IGNORE INTO seats (id, table_id, name)
        VALUES
            (1, 1, 'Seat 1'),
            (2, 1, 'Seat 2'),
            (3, 2, 'Seat 3');

        INSERT OR IGNORE INTO users
            (id, name, role, assigned_table_id, assigned_seat_id)
        VALUES
            (3, 'Second Regular User', 'user', 2, 3);

        UPDATE users
        SET assigned_table_id = 1, assigned_seat_id = 1
        WHERE id = 2;

        INSERT OR IGNORE INTO tasks
            (id, room_id, table_id, title, description, status)
        VALUES
            (100, 1, 1, 'Organize Table 1',
             'Arrange the items on Table 1', 'To do');

        INSERT OR IGNORE INTO tasks
            (id, room_id, table_id, seat_id, title, description, status)
        VALUES
            (101, 1, 2, 3, 'Prepare Seat 3',
             'Prepare the assigned seat', 'In progress');

        INSERT OR IGNORE INTO subtasks (id, task_id, title, completed)
        VALUES
            (100, 100, 'Arrange office items', 0),
            (101, 100, 'Clean the table', 0),
            (102, 101, 'Check seat arrangement', 0);
        ",
    )?;

    println!("Sample data seeded successfully!");

    Ok(())
}
