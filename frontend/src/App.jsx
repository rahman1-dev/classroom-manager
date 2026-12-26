import { useEffect, useState } from "react";
import axios from "axios";
import {
  LayoutDashboard,
  Users,
  ClipboardList,
  Map,
  Plus,
  Search,
  CheckCircle2,
  Clock,
  Circle,
  Trash2,
  School,
  Pencil,
} from "lucide-react";
import "./App.css";

const API = "";

const USERS = [
  { id: 1, name: "Admin", role: "Administrator" },
  { id: 2, name: "Rahman", role: "Regular User" },
  { id: 3, name: "Table User", role: "Regular User" },
];

const columns = [
  { id: "todo", title: "To Do", icon: Circle },
  { id: "in_progress", title: "In Progress", icon: Clock },
  { id: "done", title: "Done", icon: CheckCircle2 },
];

function App() {
  const [activeTab, setActiveTab] = useState("dashboard");

  const [currentUser, setCurrentUser] = useState(() => {
    const savedUserId = Number(localStorage.getItem("classroomManagerUserId"));

    return USERS.find((user) => user.id === savedUserId) || USERS[0];
  });

  const headers = {
    "x-user-id": String(currentUser.id),
  };

  const isAdmin = currentUser.role === "Administrator";
  const [tasks, setTasks] = useState([]);
  const [rooms, setRooms] = useState([]);
  const [tables, setTables] = useState([]);
  const [seatsByTable, setSeatsByTable] = useState({});
  const [selectedAssignment, setSelectedAssignment] = useState(null);
  const [floorError, setFloorError] = useState("");
  const [selectedRoom, setSelectedRoom] = useState("");
  const [search, setSearch] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  // Create Task Form States
  const [showTaskForm, setShowTaskForm] = useState(false);
  const [taskTitle, setTaskTitle] = useState("");
  const [taskDescription, setTaskDescription] = useState("");
  const [assignmentType, setAssignmentType] = useState("table");
  const [selectedTable, setSelectedTable] = useState("");
  const [selectedSeat, setSelectedSeat] = useState("");
  const [taskError, setTaskError] = useState("");
  const [creatingTask, setCreatingTask] = useState(false);

  // Class Management States
  const [showClassForm, setShowClassForm] = useState(false);
  const [className, setClassName] = useState("");
  const [classError, setClassError] = useState("");
  const [creatingClass, setCreatingClass] = useState(false);

  // Table Management States
  const [showTableForm, setShowTableForm] = useState(false);
  const [tableName, setTableName] = useState("");
  const [tableError, setTableError] = useState("");
  const [creatingTable, setCreatingTable] = useState(false);
  // console.log("DROPDOWN DEBUG:", {
  //   selectedRoom,
  //   tables,
  //   seatsByTable,
  // });

  // EDIT CLASS
  const editClass = async (room) => {
    const name = window.prompt("Enter new class name:", room.name);

    if (name === null || !name.trim()) return;

    try {
      const response = await axios.patch(
        `${API}/api/rooms/${room.id}`,
        { name: name.trim() },
        { headers },
      );

      setRooms((previous) =>
        previous.map((item) => (item.id === room.id ? response.data : item)),
      );

      alert("Class updated successfully!");
    } catch (error) {
      console.error("EDIT CLASS ERROR:", error);

      alert(error.response?.data || "Unable to update class.");
    }
  };

  // CREATE CLASS
  const createClass = async (e) => {
    e.preventDefault();

    if (!className.trim()) {
      setClassError("Please enter a class name.");
      return;
    }

    try {
      setCreatingClass(true);
      setClassError("");

      const response = await axios.post(
        `${API}/api/rooms`,
        { name: className.trim() },
        { headers },
      );

      setRooms((previous) => [...previous, response.data]);

      setSelectedRoom(String(response.data.id));
      setClassName("");
      setShowClassForm(false);

      alert("Class created successfully!");
    } catch (error) {
      console.error("CREATE CLASS ERROR:", error);

      setClassError(error.response?.data || "Unable to create class.");
    } finally {
      setCreatingClass(false);
    }
  };

  //Create table
  const createTable = async (e) => {
    e.preventDefault();

    if (!selectedRoom) {
      setTableError("Please select a class first.");
      return;
    }

    if (!tableName.trim()) {
      setTableError("Please enter a table name.");
      return;
    }

    try {
      setCreatingTable(true);
      setTableError("");

      const response = await axios.post(
        `${API}/api/rooms/${selectedRoom}/tables`,
        { name: tableName.trim() },
        { headers },
      );

      setTables((prev) => [...prev, response.data]);

      setSeatsByTable((prev) => ({
        ...prev,
        [response.data.id]: [],
      }));

      setTableName("");
      setShowTableForm(false);

      alert("Table created successfully!");
    } catch (error) {
      console.error("CREATE TABLE ERROR:", error);
      setTableError(error.response?.data || "Unable to create table.");
    } finally {
      setCreatingTable(false);
    }
  };

  // DELETE CLASS
  const deleteClass = async (room) => {
    const confirmDelete = window.confirm(
      `Are you sure you want to delete "${room.name}"? Related classroom data may also be deleted.`,
    );

    if (!confirmDelete) return;

    try {
      await axios.delete(`${API}/api/rooms/${room.id}`, { headers });

      const remainingRooms = rooms.filter((item) => item.id !== room.id);

      setRooms(remainingRooms);

      if (selectedRoom === String(room.id)) {
        setSelectedRoom(
          remainingRooms.length > 0 ? String(remainingRooms[0].id) : "",
        );

        setTables([]);
        setSeatsByTable({});
        setSelectedAssignment(null);
      }

      const taskResponse = await axios.get(`${API}/api/tasks`, { headers });
      setTasks(taskResponse.data);

      alert("Class deleted successfully!");
    } catch (error) {
      console.error("DELETE CLASS ERROR:", error);

      alert(error.response?.data || "Unable to delete class.");
    }
  };

  // Fetch tables and seats
  useEffect(() => {
    if (!selectedRoom) return;

    async function loadFloorPlan() {
      try {
        setFloorError("");

        const tableResponse = await axios.get(
          `${API}/api/rooms/${selectedRoom}/tables`,
        );

        const fetchedTables = tableResponse.data;
        setTables(fetchedTables);

        const seatResults = await Promise.all(
          fetchedTables.map(async (table) => {
            const response = await axios.get(
              `${API}/api/tables/${table.id}/seats`,
            );

            return [table.id, response.data];
          }),
        );

        setSeatsByTable(Object.fromEntries(seatResults));
        // console.log(
        //   "ALL SEAT DATA:",
        //   JSON.stringify(Object.fromEntries(seatResults), null, 2),
        // );
      } catch (err) {
        console.error(err);
        setFloorError("Unable to load classroom tables and seats.");
      }
    }

    loadFloorPlan();
  }, [selectedRoom, showTaskForm]);

  // Fetch rooms and tasks whenever the account changes
  useEffect(() => {
    let cancelled = false;

    async function loadData() {
      try {
        setLoading(true);
        setError("");

        const [roomResponse, taskResponse] = await Promise.all([
          axios.get(`${API}/api/rooms`),
          axios.get(`${API}/api/tasks`, {
            headers: {
              "x-user-id": String(currentUser.id),
            },
          }),
        ]);

        if (cancelled) return;

        setRooms(roomResponse.data);
        setTasks(taskResponse.data);

        setSelectedRoom((previousRoom) => {
          const roomStillExists = roomResponse.data.some(
            (room) => String(room.id) === previousRoom,
          );

          if (roomStillExists) return previousRoom;

          return roomResponse.data.length > 0
            ? String(roomResponse.data[0].id)
            : "";
        });
      } catch (err) {
        if (cancelled) return;

        console.error("DATA FETCH ERROR:", err);

        setError("Unable to fetch classroom data.");
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    }

    loadData();

    return () => {
      cancelled = true;
    };
  }, [currentUser.id]);

  // Create a new task
  const createTask = async (e) => {
    e.preventDefault();

    if (!selectedRoom) {
      setTaskError("Please select a room first.");
      return;
    }

    if (!taskTitle.trim()) {
      setTaskError("Please enter a task title.");
      return;
    }

    if (assignmentType === "table" && !selectedTable) {
      setTaskError("Please select a table.");
      return;
    }

    if (assignmentType === "seat" && !selectedSeat) {
      setTaskError("Please select a seat.");
      return;
    }

    try {
      setCreatingTask(true);
      setTaskError("");

      const payload = {
        room_id: Number(selectedRoom),
        table_id: assignmentType === "table" ? Number(selectedTable) : null,
        seat_id: assignmentType === "seat" ? Number(selectedSeat) : null,
        title: taskTitle.trim(),
        description: taskDescription.trim(),
      };

      await axios.post(`${API}/api/tasks`, payload, { headers });

      const response = await axios.get(`${API}/api/tasks`, { headers });
      setTasks(response.data);

      setTaskTitle("");
      setTaskDescription("");
      setSelectedTable("");
      setSelectedSeat("");
      setShowTaskForm(false);

      alert("Task created successfully!");
    } catch (error) {
      console.error("Task creation failed:", error);
      setTaskError(error.response?.data?.message || "Unable to create task.");
    } finally {
      setCreatingTask(false);
    }
  };

  // Update task status
  const moveTask = async (id, status) => {
    try {
      await axios.patch(
        `${API}/api/tasks/${id}/status`,
        { status },
        { headers },
      );

      setTasks((previous) =>
        previous.map((task) => (task.id === id ? { ...task, status } : task)),
      );
    } catch (err) {
      console.error(err);
      alert(
        err.response?.status === 403
          ? "You are not allowed to update this task."
          : "Unable to update task status.",
      );
    }
  };

  // Delete task
  const deleteTask = async (id) => {
    const confirmDelete = window.confirm(
      "Are you sure you want to delete this task? Its subtasks will also be deleted.",
    );

    if (!confirmDelete) return;

    try {
      await axios.delete(`${API}/api/tasks/${id}`, { headers });

      setTasks((previous) => previous.filter((task) => task.id !== id));
    } catch (error) {
      console.error("DELETE TASK ERROR:", error);

      alert(
        error.response?.status === 403
          ? "Only administrators can delete tasks."
          : "Unable to delete task.",
      );
    }
  };

  // Edit existing task
  const editTask = async (task) => {
    const title = window.prompt("Enter task title:", task.title);

    if (title === null || !title.trim()) return;

    const description = window.prompt(
      "Enter task description:",
      task.description || "",
    );

    if (description === null) return;

    try {
      const response = await axios.patch(
        `${API}/api/tasks/${task.id}`,
        {
          title: title.trim(),
          description: description.trim(),
        },
        { headers },
      );

      setTasks((previous) =>
        previous.map((item) => (item.id === task.id ? response.data : item)),
      );

      alert("Task updated successfully!");
    } catch (error) {
      console.error("EDIT TASK ERROR:", error);
      alert("Unable to update task.");
    }
  };

  // Filter tasks belonging to selected room
  const roomTasks = tasks.filter(
    (task) => String(task.room_id) === selectedRoom,
  );

  const filteredTasks = roomTasks.filter((task) =>
    task.title.toLowerCase().includes(search.toLowerCase()),
  );

  // Dashboard statistics
  const todoCount = roomTasks.filter((t) => t.status === "todo").length;

  const progressCount = roomTasks.filter(
    (t) => t.status === "in_progress",
  ).length;

  const doneCount = roomTasks.filter((t) => t.status === "done").length;

  const selectedRoomName =
    rooms.find((room) => String(room.id) === selectedRoom)?.name ||
    "Select a room";

  // Display task assignment
  const getAssignment = (task) => {
    if (task.table_id) return `Table ID: ${task.table_id}`;
    if (task.seat_id) return `Seat ID: ${task.seat_id}`;
    return "Unassigned";
  };

  return (
    <div className="app">
      {/* SIDEBAR */}
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-icon">C</div>
          <span>ClassRoom</span>
        </div>

        <p className="menu-label">WORKSPACE</p>

        <button
          className={`nav-item ${activeTab === "dashboard" ? "active" : ""}`}
          onClick={() => setActiveTab("dashboard")}
        >
          <LayoutDashboard size={19} />
          Dashboard
        </button>

        <button
          className={`nav-item ${activeTab === "tasks" ? "active" : ""}`}
          onClick={() => setActiveTab("tasks")}
        >
          <ClipboardList size={19} />
          Tasks
        </button>

        <button
          className={`nav-item ${activeTab === "floor" ? "active" : ""}`}
          onClick={() => setActiveTab("floor")}
        >
          <Map size={19} />
          Floor Plan
        </button>

        {isAdmin && (
          <button
            className="primary-btn"
            onClick={() => {
              setTableError("");
              setTableName("");
              setShowTableForm(true);
            }}
          >
            <Plus size={18} />
            Add Table
          </button>
        )}

        <button
          className={`nav-item ${activeTab === "classes" ? "active" : ""}`}
          onClick={() => setActiveTab("classes")}
        >
          <School size={19} />
          Classes
        </button>

        <button
          className={`nav-item ${activeTab === "team" ? "active" : ""}`}
          onClick={() => setActiveTab("team")}
        >
          <Users size={19} />
          Members
        </button>

        <div className="sidebar-bottom">
          <div className="profile">
            <div className="avatar">{currentUser.name.charAt(0)}</div>

            <div>
              <strong>{currentUser.name}</strong>
              <small>{currentUser.role}</small>
            </div>
          </div>

          <select
            value={currentUser.id}
            onChange={(e) => {
              const selectedUser = USERS.find(
                (user) => user.id === Number(e.target.value),
              );

              if (selectedUser) {
                setCurrentUser(selectedUser);

                localStorage.setItem(
                  "classroomManagerUserId",
                  String(selectedUser.id),
                );
              }
            }}
            style={{ width: "100%", marginTop: "12px" }}
          >
            {USERS.map((user) => (
              <option key={user.id} value={user.id}>
                Switch to {user.name}
              </option>
            ))}
          </select>
        </div>
      </aside>

      {/* MAIN CONTENT */}
      <main className="main">
        <header className="topbar">
          <div>
            <span className="breadcrumb">Workspace / </span>
            <strong>
              {activeTab === "floor"
                ? "Floor Plan"
                : activeTab === "tasks"
                  ? "Tasks"
                  : activeTab === "team"
                    ? "Members"
                    : "Dashboard"}
            </strong>
          </div>

          <select
            className="room-dropdown"
            value={selectedRoom}
            onChange={(e) => setSelectedRoom(e.target.value)}
          >
            {rooms.map((room) => (
              <option key={room.id} value={String(room.id)}>
                {room.name}
              </option>
            ))}
          </select>
        </header>

        <section className="content">
          {loading ? (
            <div className="message">Loading classroom data...</div>
          ) : error ? (
            <div className="error-message">{error}</div>
          ) : (
            <>
              {/* DASHBOARD */}
              {activeTab === "dashboard" && (
                <>
                  <div className="page-heading">
                    <div>
                      <h1>Welcome, {currentUser.name} 👋</h1>
                      <p>Here's what's happening in {selectedRoomName}.</p>
                    </div>

                    {isAdmin && (
                      <button
                        className="primary-btn"
                        onClick={() => {
                          setShowClassForm(false);
                          setClassError("");
                          setTaskError("");
                          setShowTaskForm(true);
                        }}
                        type="button"
                      >
                        + Create Task
                      </button>
                    )}

                    <button
                      className="primary-btn"
                      onClick={() => setActiveTab("tasks")}
                    >
                      <Plus size={18} /> View Tasks
                    </button>
                  </div>

                  <div className="stats-grid">
                    <StatCard
                      title="Total Tasks"
                      value={roomTasks.length}
                      icon={<ClipboardList />}
                    />

                    <StatCard
                      title="To Do"
                      value={todoCount}
                      icon={<Circle />}
                    />

                    <StatCard
                      title="In Progress"
                      value={progressCount}
                      icon={<Clock />}
                    />

                    <StatCard
                      title="Completed"
                      value={doneCount}
                      icon={<CheckCircle2 />}
                    />
                  </div>

                  <div className="section-heading">
                    <div>
                      <h2>Task Overview</h2>
                      <p>Manage classroom activities.</p>
                    </div>

                    <button
                      className="text-btn"
                      onClick={() => setActiveTab("tasks")}
                    >
                      View all →
                    </button>
                  </div>

                  <TaskBoard
                    key={currentUser.id}
                    editTask={editTask}
                    tasks={roomTasks}
                    moveTask={moveTask}
                    deleteTask={deleteTask}
                    getAssignment={getAssignment}
                    headers={headers}
                    isAdmin={isAdmin}
                  />
                </>
              )}

              {/* TASK MANAGEMENT */}
              {activeTab === "tasks" && (
                <>
                  <div className="page-heading">
                    <div>
                      <h1>Task Management</h1>
                      <p>Manage tasks stored in your database.</p>
                    </div>

                    {isAdmin && (
                      <button
                        className="primary-btn"
                        onClick={() => {
                          setShowClassForm(false);
                          setClassError("");
                          setTaskError("");
                          setShowTaskForm(true);
                        }}
                        type="button"
                      >
                        <Plus size={18} /> Create Task
                      </button>
                    )}
                  </div>

                  <div className="search-box">
                    <Search size={18} />
                    <input
                      placeholder="Search tasks..."
                      value={search}
                      onChange={(e) => setSearch(e.target.value)}
                    />
                  </div>

                  <TaskBoard
                    key={currentUser.id}
                    tasks={filteredTasks}
                    moveTask={moveTask}
                    deleteTask={deleteTask}
                    getAssignment={getAssignment}
                    editTask={editTask}
                    headers={headers}
                    isAdmin={isAdmin}
                  />
                </>
              )}

              {/* FLOOR PLAN */}
              {activeTab === "floor" && (
                <>
                  <div className="page-heading">
                    <div>
                      <h1>Classroom Floor Plan</h1>
                      <p>{selectedRoomName} — Tables and Seats</p>
                    </div>
                  </div>

                  {floorError && (
                    <div className="error-message">{floorError}</div>
                  )}

                  <div className="floor-plan">
                    {tables.map((table) => {
                      const seats = seatsByTable[table.id] || [];

                      const tableTasks = roomTasks.filter(
                        (task) =>
                          Number(task.table_id) === Number(table.id) ||
                          seats.some(
                            (seat) => Number(task.seat_id) === Number(seat.id),
                          ),
                      );

                      return (
                        <div className="table-card" key={table.id}>
                          <h3>{table.name}</h3>

                          <div className="seats">
                            {seats.map((seat) => {
                              const seatTasks = roomTasks.filter(
                                (task) =>
                                  Number(task.seat_id) === Number(seat.id),
                              );

                              return (
                                <button
                                  className="seat"
                                  key={seat.id}
                                  onClick={() =>
                                    setSelectedAssignment({
                                      type: "seat",
                                      id: seat.id,
                                      name: seat.name,
                                    })
                                  }
                                >
                                  <Users size={20} />
                                  <strong>{seat.name}</strong>
                                  <small>
                                    {seatTasks.length} assigned tasks
                                  </small>
                                </button>
                              );
                            })}
                          </div>

                          <div className="table-status">
                            {tableTasks.length} total assigned tasks
                          </div>

                          <button
                            className="text-btn"
                            onClick={() =>
                              setSelectedAssignment({
                                type: "table",
                                id: table.id,
                                name: table.name,
                              })
                            }
                          >
                            View table tasks →
                          </button>
                        </div>
                      );
                    })}
                  </div>

                  {selectedAssignment && (
                    <div
                      className="section-heading"
                      style={{ marginTop: "30px" }}
                    >
                      <div>
                        <h2>{selectedAssignment.name} Tasks</h2>
                        <p>Tasks assigned to this location.</p>
                      </div>

                      <button
                        className="text-btn"
                        onClick={() => setSelectedAssignment(null)}
                      >
                        Clear selection
                      </button>
                    </div>
                  )}

                  {selectedAssignment && (
                    <div className="member-list">
                      {roomTasks
                        .filter((task) =>
                          selectedAssignment.type === "table"
                            ? Number(task.table_id) === selectedAssignment.id
                            : Number(task.seat_id) === selectedAssignment.id,
                        )
                        .map((task) => (
                          <div className="member" key={task.id}>
                            <div>
                              <strong>{task.title}</strong>
                              <small>Status: {task.status}</small>
                            </div>
                          </div>
                        ))}
                    </div>
                  )}
                </>
              )}

              {/* MEMBERS */}
              {activeTab === "team" && (
                <>
                  <div className="page-heading">
                    <div>
                      <h1>Classroom Members</h1>
                      <p>Demo accounts configured in the backend.</p>
                    </div>
                  </div>

                  <div className="member-list">
                    {[
                      ["Admin", "Administrator"],
                      ["Rahman", "Seat 1"],
                      ["Table User", "Table A"],
                    ].map(([name, role]) => (
                      <div className="member" key={name}>
                        <div className="avatar">{name[0]}</div>
                        <div>
                          <strong>{name}</strong>
                          <small>{role}</small>
                        </div>
                      </div>
                    ))}
                  </div>
                </>
              )}

              {/* CLASS MANAGEMENT */}
              {activeTab === "classes" && (
                <>
                  <div className="page-heading">
                    <div>
                      <h1>Class Management</h1>
                      <p>Create and manage your classrooms.</p>
                    </div>

                    {isAdmin && (
                      <button
                        className="primary-btn"
                        onClick={() => {
                          setShowTaskForm(false);
                          setTaskError("");
                          setClassError("");
                          setClassName("");
                          setShowClassForm(true);
                        }}
                        type="button"
                      >
                        <Plus size={18} />
                        Create Class
                      </button>
                    )}
                  </div>

                  <div className="member-list">
                    {rooms.map((room) => (
                      <div className="member" key={room.id}>
                        <div className="avatar">
                          <School size={20} />
                        </div>

                        <div style={{ flex: 1 }}>
                          <strong>{room.name}</strong>
                          <small>Class ID: {room.id}</small>
                        </div>

                        <button
                          type="button"
                          onClick={() => {
                            setSelectedRoom(String(room.id));
                            setActiveTab("dashboard");
                          }}
                        >
                          Select
                        </button>

                        {isAdmin && (
                          <button type="button" onClick={() => editClass(room)}>
                            <Pencil size={16} />
                            Edit
                          </button>
                        )}
                        {isAdmin && (
                          <button
                            type="button"
                            className="delete-task-btn"
                            onClick={() => deleteClass(room)}
                          >
                            <Trash2 size={16} />
                            Delete
                          </button>
                        )}
                      </div>
                    ))}

                    {rooms.length === 0 && (
                      <p className="empty-state">
                        No classes created yet. Click Create Class to get
                        started.
                      </p>
                    )}
                  </div>
                </>
              )}
            </>
          )}
        </section>
      </main>

      {/* CREATE CLASS MODAL */}
      {isAdmin && showClassForm && (
        <div className="modal-overlay">
          <div className="task-modal">
            <h2>Create New Class</h2>

            <form onSubmit={createClass}>
              <label htmlFor="class-name">Class Name</label>

              <input
                id="class-name"
                type="text"
                placeholder="Enter class name"
                value={className}
                onChange={(e) => setClassName(e.target.value)}
                required
              />

              {classError && <p className="error-message">{classError}</p>}

              <div className="modal-actions">
                <button
                  type="button"
                  className="cancel-btn"
                  onClick={() => {
                    setShowClassForm(false);
                    setClassError("");
                  }}
                >
                  Cancel
                </button>

                <button type="submit" disabled={creatingClass}>
                  {creatingClass ? "Creating..." : "Create Class"}
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* CREATE TABLE MODAL */}
      {isAdmin && showTableForm && (
        <div className="modal-overlay">
          <div className="task-modal">
            <h2>Add Table</h2>

            <form onSubmit={createTable}>
              <label htmlFor="table-name">Table Name</label>

              <input
                id="table-name"
                type="text"
                placeholder="Enter table name"
                value={tableName}
                onChange={(e) => setTableName(e.target.value)}
                required
              />

              {tableError && <p className="error-message">{tableError}</p>}

              <div className="modal-actions">
                <button type="button" onClick={() => setShowTableForm(false)}>
                  Cancel
                </button>

                <button type="submit" disabled={creatingTable}>
                  {creatingTable ? "Creating..." : "Create Table"}
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* CREATE TASK MODAL */}
      {isAdmin && showTaskForm && (
        <div
          className="modal-overlay"
          onMouseDown={(event) => {
            if (event.target === event.currentTarget) {
              setShowTaskForm(false);
              setTaskError("");
            }
          }}
        >
          <div
            className="task-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="create-task-heading"
          >
            <h2 id="create-task-heading">Create New Task</h2>

            <form onSubmit={createTask}>
              <label htmlFor="task-title">Task Title</label>

              <input
                id="task-title"
                type="text"
                placeholder="Enter task title"
                value={taskTitle}
                onChange={(event) => setTaskTitle(event.target.value)}
                maxLength={120}
                required
              />

              <label htmlFor="task-description">Description</label>

              <textarea
                id="task-description"
                placeholder="Enter task description"
                value={taskDescription}
                onChange={(event) => setTaskDescription(event.target.value)}
                rows={4}
              />

              <label htmlFor="task-room">Select Room</label>

              <select
                id="task-room"
                value={selectedRoom}
                onChange={(event) => {
                  setSelectedRoom(event.target.value);
                  setSelectedTable("");
                  setSelectedSeat("");
                  setTaskError("");
                }}
                required
              >
                <option value="">Choose a room</option>

                {rooms.map((room) => (
                  <option key={room.id} value={String(room.id)}>
                    {room.name}
                  </option>
                ))}
              </select>

              <label htmlFor="assignment-type">Assignment Type</label>

              <select
                id="assignment-type"
                value={assignmentType}
                onChange={(event) => {
                  setAssignmentType(event.target.value);
                  setSelectedTable("");
                  setSelectedSeat("");
                  setTaskError("");
                }}
              >
                <option value="table">Group Task (Table)</option>
                <option value="seat">Individual Task (Seat)</option>
              </select>

              {assignmentType === "table" ? (
                <>
                  {/* <label htmlFor="task-table">Select Table</label>

                  <select
                    id="task-table"
                    value={selectedTable}
                    onChange={(event) => {
                      setSelectedTable(event.target.value);
                      setTaskError("");
                    }}
                    required
                  >
                    <option value="">Choose a table</option>

                    {tables.map((table) => (
                      <option key={table.id} value={table.id}>
                        {`Table: ${table.name}`}
                      </option>
                    ))}
                  </select> */}
                  <label htmlFor="task-table">Select Table</label>

                  <div style={{ color: "#172033", marginBottom: "10px" }}>
                    Available Tables: {tables.length}
                  </div>

                  <select
                    id="task-table"
                    value={selectedTable}
                    onChange={(event) => setSelectedTable(event.target.value)}
                    style={{
                      display: "block",
                      width: "100%",
                      height: "45px",
                      color: "#000000",
                      backgroundColor: "#ffffff",
                      border: "2px solid #4f46e5",
                      fontSize: "16px",
                      opacity: 1,
                      appearance: "auto",
                    }}
                  >
                    <option value="">Choose a table</option>

                    {tables.map((table) => (
                      <option
                        key={table.id}
                        value={String(table.id)}
                        style={{
                          color: "#000000",
                          backgroundColor: "#ffffff",
                        }}
                      >
                        {table.name}
                      </option>
                    ))}
                  </select>
                </>
              ) : (
                <>
                  <label htmlFor="task-seat">Select Seat</label>

                  <select
                    id="task-seat"
                    value={selectedSeat}
                    onChange={(event) => {
                      setSelectedSeat(event.target.value);
                      setTaskError("");
                    }}
                    required
                    style={{
                      display: "block",
                      width: "100%",
                      height: "45px",
                      color: "#000000",
                      backgroundColor: "#ffffff",
                      border: "2px solid #4f46e5",
                      fontSize: "16px",
                      opacity: 1,
                      appearance: "auto",
                    }}
                  >
                    <option value="">Choose a seat</option>

                    {tables.map((table) =>
                      (seatsByTable[table.id] || []).map((seat) => (
                        <option key={seat.id} value={String(seat.id)}>
                          {table.name} — {seat.name}
                        </option>
                      )),
                    )}
                  </select>
                </>
              )}

              {taskError && (
                <p className="error-message" role="alert">
                  {taskError}
                </p>
              )}

              <div className="modal-actions">
                <button
                  type="button"
                  className="cancel-btn"
                  disabled={creatingTask}
                  onClick={() => {
                    setShowTaskForm(false);
                    setTaskError("");
                  }}
                >
                  Cancel
                </button>

                <button type="submit" disabled={creatingTask}>
                  {creatingTask ? "Creating..." : "Create Task"}
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}

// DASHBOARD STAT CARD
function StatCard({ title, value, icon }) {
  return (
    <div className="stat-card">
      <div className="stat-icon">{icon}</div>
      <p>{title}</p>
      <h2>{value}</h2>
    </div>
  );
}

// KANBAN BOARD
function TaskBoard({
  tasks,
  moveTask,
  getAssignment,
  deleteTask,
  editTask,
  headers,
  isAdmin,
}) {
  const [expandedTask, setExpandedTask] = useState(null);
  const [subtasks, setSubtasks] = useState({});
  const [newSubtask, setNewSubtask] = useState("");
  const [subtaskError, setSubtaskError] = useState("");
  const [subtaskLoading, setSubtaskLoading] = useState(false);

  // Fetch subtasks for a task
  const loadSubtasks = async (taskId) => {
    try {
      const response = await axios.get(`${API}/api/tasks/${taskId}/subtasks`, {
        headers,
      });

      setSubtasks((previous) => ({
        ...previous,
        [taskId]: response.data,
      }));
    } catch (error) {
      console.error(error);
      setSubtaskError("Unable to load subtasks.");
    }
  };

  // Expand or collapse task details
  const toggleSubtasks = async (taskId) => {
    setSubtaskError("");

    if (expandedTask === taskId) {
      setExpandedTask(null);
      return;
    }

    setExpandedTask(taskId);
    await loadSubtasks(taskId);
  };

  // Add a subtask
  const addSubtask = async (taskId) => {
    if (!newSubtask.trim()) {
      setSubtaskError("Enter a subtask title.");
      return;
    }

    try {
      setSubtaskLoading(true);
      setSubtaskError("");

      await axios.post(
        `${API}/api/tasks/${taskId}/subtasks`,
        { title: newSubtask.trim() },
        { headers },
      );

      setNewSubtask("");
      await loadSubtasks(taskId);
    } catch (error) {
      console.error(error);
      setSubtaskError("Unable to create subtask.");
    } finally {
      setSubtaskLoading(false);
    }
  };

  // Complete a subtask
  const completeSubtask = async (subtaskId, taskId) => {
    try {
      setSubtaskError("");

      const response = await axios.patch(
        `${API}/api/subtasks/${subtaskId}/complete`,
        {},
        { headers },
      );

      console.log("Subtask updated:", response.data);
      await loadSubtasks(taskId);
    } catch (error) {
      console.error("SUBTASK UPDATE ERROR:", error);
      console.log("Status:", error.response?.status);
      console.log("Response:", error.response?.data);

      setSubtaskError(
        `Update failed: ${error.response?.status || "Network error"}`,
      );
    }
  };

  return (
    <div className="board">
      {columns.map((column) => {
        const Icon = column.icon;

        const columnTasks = tasks.filter((task) => task.status === column.id);

        return (
          <div className="board-column" key={column.id}>
            <div className="column-heading">
              <div>
                <Icon size={18} />
                <strong>{column.title}</strong>
              </div>

              <span>{columnTasks.length}</span>
            </div>

            {columnTasks.map((task) => {
              const taskSubtasks = subtasks[task.id] || [];

              const completedCount = taskSubtasks.filter(
                (subtask) => subtask.is_completed,
              ).length;

              return (
                <div className="task-card" key={task.id}>
                  <h3>{task.title}</h3>

                  <p>{task.description || "No description provided."}</p>

                  <div className="task-assignment">
                    Assigned to: <strong>{getAssignment(task)}</strong>
                  </div>

                  <select
                    value={task.status}
                    onChange={(e) => moveTask(task.id, e.target.value)}
                    aria-label={`Change status of ${task.title}`}
                  >
                    <option value="todo">To Do</option>
                    <option value="in_progress">In Progress</option>
                    <option value="done">Done</option>
                  </select>

                  {/* EDIT TASK BUTTON */}
                  {isAdmin && (
                    <button type="button" onClick={() => editTask(task)}>
                      Edit Task
                    </button>
                  )}

                  {/* DELETE TASK BUTTON */}
                  {isAdmin && (
                    <button
                      type="button"
                      className="delete-task-btn"
                      onClick={() => deleteTask(task.id)}
                    >
                      <Trash2 size={16} />
                      Delete Task
                    </button>
                  )}

                  <button
                    type="button"
                    className="text-btn subtask-toggle"
                    onClick={() => toggleSubtasks(task.id)}
                  >
                    {expandedTask === task.id
                      ? "Hide Subtasks ↑"
                      : "Manage Subtasks ↓"}
                  </button>

                  {expandedTask === task.id && (
                    <div className="subtask-section">
                      <h4>
                        Subtasks ({completedCount}/{taskSubtasks.length}{" "}
                        completed)
                      </h4>

                      {subtaskError && (
                        <p className="error-message">{subtaskError}</p>
                      )}

                      {taskSubtasks.map((subtask) => (
                        <div className="subtask-item" key={subtask.id}>
                          <label>
                            <input
                              type="checkbox"
                              checked={Boolean(subtask.is_completed)}
                              onChange={() =>
                                completeSubtask(subtask.id, task.id)
                              }
                            />

                            <span
                              className={
                                subtask.is_completed ? "subtask-completed" : ""
                              }
                            >
                              {subtask.title}
                            </span>
                          </label>
                        </div>
                      ))}

                      {taskSubtasks.length === 0 && (
                        <p className="empty-state">No subtasks added yet.</p>
                      )}

                      {isAdmin && (
                        <div className="subtask-input">
                          <input
                            type="text"
                            placeholder="Enter subtask title"
                            value={newSubtask}
                            onChange={(e) => setNewSubtask(e.target.value)}
                          />

                          <button
                            type="button"
                            disabled={subtaskLoading}
                            onClick={() => addSubtask(task.id)}
                          >
                            {subtaskLoading ? "Adding..." : "Add"}
                          </button>
                        </div>
                      )}
                    </div>
                  )}
                </div>
              );
            })}

            {columnTasks.length === 0 && (
              <p className="empty-state">No tasks here yet.</p>
            )}
          </div>
        );
      })}
    </div>
  );
}

export default App;
