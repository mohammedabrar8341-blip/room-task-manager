# Room Task Manager

## Project Overview

Room Task Manager is a full-stack application designed to manage rooms, tables, seats, tasks and subtasks.

It provides an admin-controlled task management system with role-based permissions, a Kanban board and a room floor plan.

## Technology Stack

### Frontend
- React.js
- Vite
- CSS
- JavaScript Fetch API

### Backend
- Rust
- Axum
- Tokio
- SQLite
- Rusqlite

## Features

### 1. Room Management
- Create rooms.
- View available rooms.
- Organize tables within rooms.

### 2. Table and Seat Management
- Admin can create tables.
- Admin can create seats under tables.
- View tables and seats.

### 3. Task Management
- Create tasks for tables or individual seats.
- Assign tasks to specific tables or seats.
- Update task status.
- Available statuses:
  - To do
  - In progress
  - Done

### 4. Subtask Management
- Create subtasks under parent tasks.
- Update subtask completion.
- Display completed subtask progress.
- A parent task cannot be marked Done while any of its subtasks remain incomplete.

### 5. Kanban Board
Displays tasks in three columns:
- To do
- In progress
- Done

### 6. Room Floor Plan
- Displays tables and their seats.
- Shows task counts by status.
- Helps monitor room-level task progress.

### 7. Role-Based Permissions
**Admin**
- Create rooms, tables and seats.
- Create tasks and subtasks.
- Update task and subtask status.

**Regular User**
- Update tasks assigned to their table or seat.
- Update subtasks belonging to their assigned tasks.
- Cannot create rooms, tables, seats, tasks or subtasks.

## Project Structure

```text
app-b/
│
├── src/
│   ├── database/
│   │   └── db.rs
│   │
│   ├── routes/
│   │   ├── room_routes.rs
│   │   ├── table_routes.rs
│   │   ├── seat_routes.rs
│   │   ├── task_routes.rs
│   │   └── subtask_routes.rs
│   │
│   ├── main.rs
│   └── tests.rs
│
├── frontend/
│   ├── src/
│   │   ├── App.jsx
│   │   └── App.css
│   └── package.json
│
├── .github/
│   └── workflows/
│       └── ci.yml
│
├── Cargo.toml
└── README.md
```

## Installation and Setup

### Prerequisites
- Rust and Cargo
- Node.js and npm

### Backend Setup

Open a terminal inside the `app-b` directory.

Install and compile dependencies:

```bash
cargo check
```

Run the backend:

```bash
cargo run
```

Backend URL:

```text
http://127.0.0.1:5001
```

The SQLite database is initialized automatically when the backend starts.

### Frontend Setup

Open another terminal:

```bash
cd frontend
npm install
npm run dev
```

Frontend URL:

```text
http://localhost:5173
```

Keep both frontend and backend servers running.

## Demo Accounts

The database initializes two sample users:

| User ID | Role | Name |
|---|---|---|
| 1 | Admin | Admin |
| 2 | Regular User | Regular User |

The frontend provides a user selector for switching between these demo accounts.

The backend currently uses the `X-User-Id` request header to identify demo users. This is a development/testing mechanism, not production-grade authentication.

## API Endpoints

| Method | Endpoint | Description |
|---|---|---|
| POST | `/api/rooms` | Create room |
| GET | `/api/rooms` | Get rooms |
| POST | `/api/tables` | Create table |
| GET | `/api/tables` | Get tables |
| POST | `/api/seats` | Create seat |
| GET | `/api/seats` | Get seats |
| POST | `/api/tasks` | Create task |
| GET | `/api/tasks` | Get tasks |
| PUT | `/api/tasks/{id}/status` | Update task status |
| POST | `/api/subtasks` | Create subtask |
| GET | `/api/subtasks` | Get subtasks |
| PUT | `/api/subtasks/{id}` | Update subtask completion |

## Task Completion Rule

A task can be marked as Done only when all its subtasks are completed.

If at least one subtask is incomplete, the backend rejects the status update.

Tasks without subtasks can be marked Done directly.

## Running Automated Tests

Run all backend tests:

```bash
cargo test
```

The project includes tests for:

1. Admin room creation.
2. Regular user room creation restriction.
3. Preventing task completion when subtasks are incomplete.

## Build Application

Check code:

```bash
cargo check
```

Build optimized release version:

```bash
cargo build --release
```

Format Rust code:

```bash
cargo fmt --all
```

## Continuous Integration

GitHub Actions is configured to:

- Check Rust formatting.
- Run automated tests.
- Build the Rust application in release mode.

Workflow file:

```text
.github/workflows/ci.yml
```

## Future Improvements

- Implement secure authentication.
- Add frontend forms for creating rooms, tables, seats and tasks.
- Add more automated integration tests.
- Add improved task filtering and assignment management.