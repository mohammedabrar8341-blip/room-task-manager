import { useEffect, useState } from "react";
import "./App.css";

const API = "http://127.0.0.1:5001/api";

function App() {
  const [tasks, setTasks] = useState([]);
  const [subtasks, setSubtasks] = useState([]);
  const [rooms, setRooms] = useState([]);
  const [tables, setTables] = useState([]);
  const [seats, setSeats] = useState([]);
  const [roomId, setRoomId] = useState(1);
  const [userId, setUserId] = useState(1);

  const [roomName, setRoomName] = useState("");
  const [tableName, setTableName] = useState("");
  const [seatName, setSeatName] = useState("");
  const [taskTitle, setTaskTitle] = useState("");
  const [taskDescription, setTaskDescription] = useState("");
  const [targetType, setTargetType] = useState("table");
  const [targetId, setTargetId] = useState("");
  const [subtaskTitle, setSubtaskTitle] = useState("");
  const [subtaskTaskId, setSubtaskTaskId] = useState("");

  const statuses = ["To do", "In progress", "Done"];

  async function loadData() {
    try {
      const [taskRes, roomRes, tableRes, seatRes, subtaskRes] =
        await Promise.all([
          fetch(`${API}/tasks`),
          fetch(`${API}/rooms`),
          fetch(`${API}/tables`),
          fetch(`${API}/seats`),
          fetch(`${API}/subtasks`),
        ]);

      const taskData = await taskRes.json();
      const roomData = await roomRes.json();
      const tableData = await tableRes.json();
      const seatData = await seatRes.json();
      const subtaskData = await subtaskRes.json();

      setTasks(taskData.tasks || []);
      setRooms(roomData.rooms || []);
      setTables(tableData.tables || []);
      setSeats(seatData.seats || []);
      setSubtasks(subtaskData.subtasks || []);
    } catch {
      alert("Cannot connect to backend. Make sure Rust server is running.");
    }
  }

  useEffect(() => {
    loadData();
  }, []);

  async function sendRequest(endpoint, method, data) {
    try {
      const response = await fetch(`${API}${endpoint}`, {
        method,
        headers: {
          "Content-Type": "application/json",
          "X-User-Id": String(userId),
        },
        body: JSON.stringify(data),
      });

      const result = await response.json();

      if (!result.success) {
        alert(result.message || "Operation failed.");
        return false;
      }

      alert(result.message || "Operation completed successfully!");
      await loadData();
      return true;
    } catch {
      alert("Request failed. Check whether the Rust server is running.");
      return false;
    }
  }

  async function createRoom(e) {
    e.preventDefault();

    if (await sendRequest("/rooms", "POST", { name: roomName })) {
      setRoomName("");
    }
  }

  async function createTable(e) {
    e.preventDefault();

    if (await sendRequest("/tables", "POST", {
      room_id: Number(roomId),
      name: tableName,
    })) {
      setTableName("");
    }
  }

  async function createSeat(e) {
    e.preventDefault();

    if (await sendRequest("/seats", "POST", {
      table_id: Number(targetId),
      name: seatName,
    })) {
      setSeatName("");
    }
  }

  async function createTask(e) {
    e.preventDefault();

    const data = {
      room_id: Number(roomId),
      table_id: targetType === "table" ? Number(targetId) : null,
      seat_id: targetType === "seat" ? Number(targetId) : null,
      title: taskTitle,
      description: taskDescription,
    };

    if (await sendRequest("/tasks", "POST", data)) {
      setTaskTitle("");
      setTaskDescription("");
    }
  }

  async function createSubtask(e) {
    e.preventDefault();

    if (await sendRequest("/subtasks", "POST", {
      task_id: Number(subtaskTaskId),
      title: subtaskTitle,
    })) {
      setSubtaskTitle("");
    }
  }

  async function updateStatus(taskId, status) {
    await sendRequest(`/tasks/${taskId}/status`, "PUT", { status });
  }

  const roomTasks = tasks.filter(
    (task) => task.room_id === Number(roomId),
  );

  const roomTables = tables.filter(
    (table) => table.room_id === Number(roomId),
  );

  const availableTargets =
    targetType === "table"
      ? roomTables
      : seats.filter((seat) =>
          roomTables.some((table) => table.id === seat.table_id),
        );

  return (
    <div className="app">
      <header>
        <h1>Room Task Manager</h1>
        <p>Manage rooms, tables, seats and tasks</p>
      </header>

      <section className="controls">
        <label>
          Select Room:
          <select
            value={roomId}
            onChange={(e) => setRoomId(Number(e.target.value))}
          >
            {rooms.map((room) => (
              <option key={room.id} value={room.id}>
                {room.name}
              </option>
            ))}
          </select>
        </label>

        <label>
          Login as:
          <select
            value={userId}
            onChange={(e) => setUserId(Number(e.target.value))}
          >
            <option value={1}>Admin</option>
            <option value={2}>Regular User</option>
            <option value={3}>Second Regular User</option>
          </select>
        </label>

        <button onClick={loadData}>Refresh</button>
      </section>

      {userId === 1 && (
        <section className="admin-panel">
          <h2>Admin Panel</h2>

          <div className="form-grid">
            <form className="admin-form" onSubmit={createRoom}>
              <h3>Create Room</h3>
              <input
                placeholder="Room name"
                value={roomName}
                onChange={(e) => setRoomName(e.target.value)}
                required
              />
              <button type="submit">Create Room</button>
            </form>

            <form className="admin-form" onSubmit={createTable}>
              <h3>Create Table</h3>
              <input
                placeholder="Table name"
                value={tableName}
                onChange={(e) => setTableName(e.target.value)}
                required
              />
              <button type="submit">Create Table</button>
            </form>

            <form className="admin-form" onSubmit={createSeat}>
              <h3>Create Seat</h3>
              <select
                value={targetId}
                onChange={(e) => setTargetId(e.target.value)}
                required
              >
                <option value="">Select a table</option>
                {roomTables.map((table) => (
                  <option key={table.id} value={table.id}>
                    {table.name}
                  </option>
                ))}
              </select>
              <input
                placeholder="Seat name"
                value={seatName}
                onChange={(e) => setSeatName(e.target.value)}
                required
              />
              <button type="submit">Create Seat</button>
            </form>

            <form className="admin-form" onSubmit={createTask}>
              <h3>Create Task</h3>
              <input
                placeholder="Task title"
                value={taskTitle}
                onChange={(e) => setTaskTitle(e.target.value)}
                required
              />
              <textarea
                placeholder="Task description"
                value={taskDescription}
                onChange={(e) => setTaskDescription(e.target.value)}
              />
              <select
                value={targetType}
                onChange={(e) => {
                  setTargetType(e.target.value);
                  setTargetId("");
                }}
              >
                <option value="table">Assign to Table</option>
                <option value="seat">Assign to Seat</option>
              </select>
              <select
                value={targetId}
                onChange={(e) => setTargetId(e.target.value)}
                required
              >
                <option value="">Select target</option>
                {availableTargets.map((target) => (
                  <option key={target.id} value={target.id}>
                    {target.name}
                  </option>
                ))}
              </select>
              <button type="submit">Create Task</button>
            </form>

            <form className="admin-form" onSubmit={createSubtask}>
              <h3>Create Subtask</h3>
              <select
                value={subtaskTaskId}
                onChange={(e) => setSubtaskTaskId(e.target.value)}
                required
              >
                <option value="">Select a task</option>
                {tasks.map((task) => (
                  <option key={task.id} value={task.id}>
                    {task.title}
                  </option>
                ))}
              </select>
              <input
                placeholder="Subtask title"
                value={subtaskTitle}
                onChange={(e) => setSubtaskTitle(e.target.value)}
                required
              />
              <button type="submit">Create Subtask</button>
            </form>
          </div>
        </section>
      )}

      <h2>Kanban Board</h2>

      <div className="kanban">
        {statuses.map((status) => (
          <div className="column" key={status}>
            <h3>{status}</h3>

            {roomTasks
              .filter((task) => task.status === status)
              .map((task) => {
                const taskSubtasks = subtasks.filter(
                  (subtask) => subtask.task_id === task.id,
                );

                const completed = taskSubtasks.filter(
                  (subtask) => subtask.completed,
                ).length;

                return (
                  <div className="task" key={task.id}>
                    <h4>{task.title}</h4>
                    <p>{task.description}</p>
                    <p>
                      Subtasks: {completed}/{taskSubtasks.length} completed
                    </p>
                    <small>
                      {task.table_id
                        ? `Table ${task.table_id}`
                        : `Seat ${task.seat_id}`}
                    </small>

                    <div className="buttons">
                      {statuses
                        .filter((s) => s !== status)
                        .map((s) => (
                          <button
                            key={s}
                            onClick={() => updateStatus(task.id, s)}
                          >
                            {s}
                          </button>
                        ))}
                    </div>
                  </div>
                );
              })}
          </div>
        ))}
      </div>

      <h2>Room Floor Plan</h2>

      <div className="floor">
        {roomTables.map((table) => (
          <div className="table-card" key={table.id}>
            <h3>{table.name}</h3>

            {statuses.map((status) => (
              <p key={status}>
                {status}:{" "}
                {
                  roomTasks.filter(
                    (task) =>
                      task.table_id === table.id && task.status === status,
                  ).length
                }
              </p>
            ))}

            {seats
              .filter((seat) => seat.table_id === table.id)
              .map((seat) => (
                <div className="seat" key={seat.id}>
                  {seat.name}
                  {statuses.map((status) => (
                    <p key={status}>
                      {status}:{" "}
                      {
                        roomTasks.filter(
                          (task) =>
                            task.seat_id === seat.id &&
                            task.status === status,
                        ).length
                      }
                    </p>
                  ))}
                </div>
              ))}
          </div>
        ))}
      </div>
    </div>
  );
}

export default App;