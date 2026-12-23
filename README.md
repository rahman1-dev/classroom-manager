# Classroom Manager

A web-based classroom management application designed to help administrators organize classrooms, manage seating arrangements, assign tasks, and monitor task progress through a centralized dashboard.

## Features

### 1. Dashboard

- View an overview of classroom activities.
- Monitor total tasks and their completion status.
- Track pending, in-progress, and completed tasks.

### 2. Class Management

- Create new classes.
- Edit existing class names.
- Delete classes.
- Select a class to manage its activities.

### 3. Classroom Management

- Organize classrooms using tables and seats.
- View classroom seating arrangements.
- Assign tasks to specific tables or seats.

### 4. Task Management

- Create and assign tasks.
- Edit task details.
- Delete tasks.
- Update task status:
  - To Do
  - In Progress
  - Done

### 5. Subtask Management

- Add subtasks to existing tasks.
- Mark subtasks as completed.
- Track task progress.

### 6. Member Management

- View classroom members.
- Support role-based access for administrators and users.

## Technology Stack

### Frontend

- React.js
- JavaScript
- Axios
- Lucide React
- CSS

### Backend

- Rust
- Axum Framework
- SQLx

### Database

- SQLite

## Project Structure

```text
Classroom-Manager/
│
├── frontend/
│   ├── src/
│   │   ├── App.jsx
│   │   ├── App.css
│   │   └── ...
│   ├── package.json
│   └── ...
│
├── backend/
│   ├── src/
│   │   ├── main.rs
│   │   ├── db.rs
│   │   ├── routes/
│   │   └── middleware/
│   ├── Cargo.toml
│   └── ...
│
└── README.md
```

## Installation and Setup

### Prerequisites

- Node.js and npm
- Rust and Cargo

### 1. Clone the Repository

```bash
git clone <repository-url>
cd Classroom-Manager
```

### 2. Start the Backend

Navigate to the backend directory:

```bash
cd backend
```

Run the backend:

```bash
cargo run
```

The backend server will start at:

```text
http://localhost:5000
```

### 3. Start the Frontend

Open another terminal and navigate to the frontend directory:

```bash
cd frontend
```

Install dependencies:

```bash
npm install
```

Start the development server:

```bash
npm run dev
```

The frontend will be available at:

```text
http://localhost:5173
```

## API Overview

| Method | Endpoint                              | Description          |
| ------ | ------------------------------------- | -------------------- |
| GET    | `/api/rooms`                          | Get all classes      |
| POST   | `/api/rooms`                          | Create a class       |
| PATCH  | `/api/rooms/{room_id}`                | Update a class       |
| DELETE | `/api/rooms/{room_id}`                | Delete a class       |
| GET    | `/api/rooms/{room_id}/tables`         | Get classroom tables |
| GET    | `/api/tables/{table_id}/seats`        | Get table seats      |
| GET    | `/api/tasks`                          | Get all tasks        |
| POST   | `/api/tasks`                          | Create a task        |
| PATCH  | `/api/tasks/{task_id}`                | Update task details  |
| PATCH  | `/api/tasks/{task_id}/status`         | Update task status   |
| DELETE | `/api/tasks/{task_id}`                | Delete a task        |
| POST   | `/api/tasks/{task_id}/subtasks`       | Create a subtask     |
| GET    | `/api/tasks/{task_id}/subtasks`       | Get subtasks         |
| PATCH  | `/api/subtasks/{subtask_id}/complete` | Complete a subtask   |

## Authentication

The backend uses user identification through request headers and supports administrator-based access control.

Example:

```http
x-user-id: 1
```

## Future Improvements

- Complete member management functionality.
- Dedicated user login and authentication.
- Real-time task updates.
- Improved reporting and analytics.
- Enhanced mobile responsiveness.

## Author

**Mohammed Abdul Rahman**

Computer Science Engineering Student

---

_Classroom Manager – Simplifying classroom organization and task management._
