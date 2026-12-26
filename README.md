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
- Assign tasks to specific tables or individual seats.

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
- Prevent a task from being marked as Done while incomplete subtasks remain.

### 6. Member Management
- Display classroom member information.
- Support administrator and regular-user roles.
- Restrict task updates according to user assignments.

## Technology Stack

### Frontend
- React.js
- JavaScript
- Axios
- Lucide React
- CSS
- Vite

### Backend
- Rust
- Axum Framework
- SQLx
- Tokio

### Database
- SQLite

## Project Structure

```text
classroom-manager/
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
│   │   ├── middleware/
│   │   └── tests.rs
│   ├── Cargo.toml
│   └── ...
│
├── .github/
│   └── workflows/
│       └── ci.yml
│
└── README.md
```

## Installation and Setup

### Prerequisites

- Node.js and npm
- Rust and Cargo
- Git

### 1. Clone the Repository

```bash
git clone https://github.com/rahman1-dev/classroom-manager.git
cd classroom-manager
```

### 2. Start the Backend

Navigate to the backend directory:

```bash
cd backend
```

Start the backend:

```bash
cargo run
```

The backend server will start at:

```text
http://localhost:5000
```

The SQLite database is initialized automatically, including the sample data.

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

## Authentication and User Roles

The application uses a prototype user-identification mechanism through the `x-user-id` HTTP request header.

Example:

```http
x-user-id: 1
```

The database includes sample users:

| User | Role | Assignment |
|---|---|---|
| admin | Administrator | Administrative access |
| rahman | Regular User | Assigned seat |
| table_user | Regular User | Assigned table |

The numeric user IDs can be checked in the SQLite `users` table.

### Administrator Permissions
- Create and manage rooms.
- Configure classroom tables and seats.
- Create and assign tasks.
- Edit and delete tasks.
- Manage subtasks.

### Regular User Permissions
- View tasks relevant to their assignment.
- Update the status of assigned tasks.
- Complete assigned subtasks.

Regular users cannot create tasks or update tasks assigned to unrelated seats or tables.

**Prototype limitation:** The current implementation uses a request header to identify users instead of a complete login system. This is intended for demonstrating role-based permissions, not production authentication. The frontend currently uses a hardcoded administrator ID.

## Task Assignment and Completion Rules

- Every task belongs to one classroom.
- A task must be assigned to exactly one table or one seat.
- Table assignments represent group tasks.
- Seat assignments represent individual tasks.
- Task assignments must belong to the selected classroom.
- Tasks support three statuses: `todo`, `in_progress`, and `done`.
- A task cannot be marked as Done while it has incomplete subtasks.
- New subtasks cannot be added to completed tasks.
- Completed subtasks cannot be reopened while their parent task remains completed.

These rules are enforced through backend validation and database constraints or triggers.

## API Overview

| Method | Endpoint | Description |
|---|---|---|
| GET | `/api/rooms` | Get all classrooms |
| POST | `/api/rooms` | Create a classroom |
| PATCH | `/api/rooms/{room_id}` | Update a classroom |
| DELETE | `/api/rooms/{room_id}` | Delete a classroom |
| GET | `/api/rooms/{room_id}/tables` | Get classroom tables |
| POST | `/api/rooms/{room_id}/tables` | Create a table |
| GET | `/api/tables/{table_id}/seats` | Get table seats |
| POST | `/api/tables/{table_id}/seats` | Create a seat |
| GET | `/api/tasks` | Get relevant tasks |
| POST | `/api/tasks` | Create a task |
| PATCH | `/api/tasks/{task_id}` | Update task details |
| PATCH | `/api/tasks/{task_id}/status` | Update task status |
| DELETE | `/api/tasks/{task_id}` | Delete a task |
| POST | `/api/tasks/{task_id}/subtasks` | Create a subtask |
| GET | `/api/tasks/{task_id}/subtasks` | Get subtasks |
| PATCH | `/api/subtasks/{subtask_id}/complete` | Toggle subtask completion |

## Testing

The backend includes automated tests covering important application behavior.

Navigate to the backend directory:

```bash
cd backend
```

Run all tests:

```bash
cargo test
```

Current test coverage includes:

1. Administrator can create tasks.
2. Regular users cannot create tasks.
3. Tasks cannot be completed while subtasks remain incomplete.
4. Subtasks cannot be added to completed tasks.
5. Completed subtasks cannot be reopened while the parent task is completed.
6. Regular users cannot update unassigned tasks.
7. Database rejects task assignments belonging to another classroom.
8. Database rejects invalid task reassignment.

### Code Formatting

Check Rust formatting:

```bash
cargo fmt --all -- --check
```

Automatically format the code:

```bash
cargo fmt --all
```

## Continuous Integration (CI)

GitHub Actions is configured through:

```text
.github/workflows/ci.yml
```

The workflow automatically runs when code is pushed or a pull request is created for the configured branches.

The backend CI pipeline performs:

1. Repository checkout.
2. Rust toolchain setup.
3. Rust formatting verification.
4. Backend compilation.
5. Automated backend tests.

The frontend production build can be verified locally using:

```bash
cd frontend
npm run build
```

## AI Usage and Development Work Log

AI assistance was used during development for:

- Understanding Rust and Axum concepts.
- Debugging backend errors.
- Reviewing database relationships and validation.
- Improving task and subtask completion rules.
- Writing and reviewing automated tests.
- Preparing project documentation.

The implementation and testing process included reviewing generated suggestions, applying changes, running commands, and checking the results.

## Rust Concepts Learned

During development, the following Rust concepts were explored and applied:

- Ownership and borrowing.
- Structs and enums.
- `Option` and `Result` types.
- Error handling.
- Async programming using `async` and `await`.
- Axum routing and request handlers.
- Shared application state.
- SQLx database queries and asynchronous operations.
- Serde serialization and deserialization.
- Backend testing.

## Acceptance Checklist

- [x] Create and manage classrooms.
- [x] Create classroom tables and seats.
- [x] Assign tasks to tables or individual seats.
- [x] Support To Do, In Progress, and Done statuses.
- [x] Create and complete subtasks.
- [x] Enforce task completion rules.
- [x] Implement administrator and regular-user permissions.
- [x] Validate task assignments against classroom relationships.
- [x] Persist application data using SQLite.
- [x] Add automated backend tests.
- [x] Configure GitHub Actions for backend CI.
- [x] Verify frontend production build.

## Known Limitations

- Authentication currently uses a user ID request header rather than a secure login system.
- The frontend currently uses a hardcoded administrator identity.
- Member management is limited and does not provide complete user CRUD functionality.
- The application is a prototype and is not intended for production deployment without additional security measures.
- Real-time updates and advanced reporting are not implemented.

## Development Time and Blockers

- Development approach: AI-assisted implementation with manual testing and debugging.
- Active development time: Not formally tracked.
- Major development challenges included learning Rust, integrating Axum with SQLite, implementing role-based permissions, and enforcing task/subtask completion rules.
- Current known blockers: None reported.

## Author

**Mohammed Abdur Rahman**

Computer Science Engineering Student

---

_Classroom Manager – Simplifying classroom organization and task management._