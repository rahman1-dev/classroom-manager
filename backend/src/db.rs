use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

async fn migrate_users_table(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mut connection = pool.acquire().await?;

    let schema: Option<String> = sqlx::query_scalar(
        "SELECT sql FROM sqlite_master
         WHERE type = 'table' AND name = 'users'",
    )
    .fetch_optional(&mut *connection)
    .await?;

    // Skip migration if the new constraint already exists.
    let schema = schema.as_deref().unwrap_or("");

    let user_constraint = schema
        .split_once("role = 'user'")
        .map(|(_, rest)| rest)
        .unwrap_or("");

    if user_constraint.contains("(table_id IS NULL AND seat_id IS NULL)") {
        return Ok(());
    }

    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *connection)
        .await?;

    sqlx::query(
        "
        CREATE TABLE users_new (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            role TEXT NOT NULL,
            table_id INTEGER,
            seat_id INTEGER,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (table_id)
                REFERENCES room_tables(id) ON DELETE SET NULL,

            FOREIGN KEY (seat_id)
                REFERENCES seats(id) ON DELETE SET NULL,

            CHECK (role IN ('admin', 'user')),

            CHECK (
                (role = 'admin' AND table_id IS NULL AND seat_id IS NULL)
                OR
                (role = 'user' AND (
                    (table_id IS NULL AND seat_id IS NULL)
                    OR
                    (table_id IS NOT NULL AND seat_id IS NULL)
                    OR
                    (table_id IS NULL AND seat_id IS NOT NULL)
                ))
            )
        )
        ",
    )
    .execute(&mut *connection)
    .await?;

    sqlx::query(
        "INSERT INTO users_new
         (id, username, role, table_id, seat_id, created_at)
         SELECT id, username, role, table_id, seat_id, created_at
         FROM users",
    )
    .execute(&mut *connection)
    .await?;

    sqlx::query("DROP TABLE users")
        .execute(&mut *connection)
        .await?;

    sqlx::query("ALTER TABLE users_new RENAME TO users")
        .execute(&mut *connection)
        .await?;

    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&mut *connection)
        .await?;

    println!("Users table migration completed!");

    Ok(())
}

// Normal application database
pub async fn init_db() -> Result<SqlitePool, sqlx::Error> {
    init_db_with_filename("classroom.db").await
}

// Reusable database initialization for application and tests
pub async fn init_db_with_filename(filename: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(filename)
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    println!("Database connected successfully!");

    // Rooms table
    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS rooms (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        ",
    )
    .execute(&pool)
    .await?;

    // Room tables
    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS room_tables (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            room_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (room_id)
                REFERENCES rooms(id)
                ON DELETE CASCADE,
            UNIQUE(room_id, name)
        )
        ",
    )
    .execute(&pool)
    .await?;

    // Seats table
    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS seats (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            table_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (table_id)
                REFERENCES room_tables(id)
                ON DELETE CASCADE,
            UNIQUE(table_id, name)
        )
        ",
    )
    .execute(&pool)
    .await?;

    // Tasks table
    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            room_id INTEGER NOT NULL,
            table_id INTEGER,
            seat_id INTEGER,
            title TEXT NOT NULL,
            description TEXT,
            status TEXT NOT NULL DEFAULT 'todo',
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (room_id)
                REFERENCES rooms(id)
                ON DELETE CASCADE,

            FOREIGN KEY (table_id)
                REFERENCES room_tables(id)
                ON DELETE CASCADE,

            FOREIGN KEY (seat_id)
                REFERENCES seats(id)
                ON DELETE CASCADE,

            CHECK (
                (table_id IS NOT NULL AND seat_id IS NULL)
                OR
                (table_id IS NULL AND seat_id IS NOT NULL)
            ),

            CHECK (status IN ('todo', 'in_progress', 'done'))
        )
        ",
    )
    .execute(&pool)
    .await?;

    // Validate task assignments when inserting tasks.
    sqlx::query(
        "
    CREATE TRIGGER IF NOT EXISTS validate_task_assignment_insert
    BEFORE INSERT ON tasks
    FOR EACH ROW
    WHEN
        (
            NEW.table_id IS NOT NULL
            AND NOT EXISTS (
                SELECT 1 FROM room_tables
                WHERE id = NEW.table_id
                AND room_id = NEW.room_id
            )
        )
        OR
        (
            NEW.seat_id IS NOT NULL
            AND NOT EXISTS (
                SELECT 1
                FROM seats
                JOIN room_tables ON seats.table_id = room_tables.id
                WHERE seats.id = NEW.seat_id
                AND room_tables.room_id = NEW.room_id
            )
        )
    BEGIN
        SELECT RAISE(ABORT, 'Task assignment does not belong to the selected room');
    END;
    ",
    )
    .execute(&pool)
    .await?;

    // Validate task assignments when updating tasks.
    sqlx::query(
        "
    CREATE TRIGGER IF NOT EXISTS validate_task_assignment_update
    BEFORE UPDATE OF room_id, table_id, seat_id ON tasks
    FOR EACH ROW
    WHEN
        (
            NEW.table_id IS NOT NULL
            AND NOT EXISTS (
                SELECT 1 FROM room_tables
                WHERE id = NEW.table_id
                AND room_id = NEW.room_id
            )
        )
        OR
        (
            NEW.seat_id IS NOT NULL
            AND NOT EXISTS (
                SELECT 1
                FROM seats
                JOIN room_tables ON seats.table_id = room_tables.id
                WHERE seats.id = NEW.seat_id
                AND room_tables.room_id = NEW.room_id
            )
        )
    BEGIN
        SELECT RAISE(ABORT, 'Task assignment does not belong to the selected room');
    END;
    ",
    )
    .execute(&pool)
    .await?;

    // Subtasks table
    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS subtasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            task_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            is_completed INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (task_id)
                REFERENCES tasks(id)
                ON DELETE CASCADE,

            CHECK (is_completed IN (0, 1))
        )
        ",
    )
    .execute(&pool)
    .await?;

    // Users table
    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            role TEXT NOT NULL,
            table_id INTEGER,
            seat_id INTEGER,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (table_id)
                REFERENCES room_tables(id)
                ON DELETE SET NULL,

            FOREIGN KEY (seat_id)
                REFERENCES seats(id)
                ON DELETE SET NULL,

            CHECK (role IN ('admin', 'user')),

            CHECK (
                    (role = 'admin' AND table_id IS NULL AND seat_id IS NULL)
                    OR
                    (role = 'user' AND (
                    (table_id IS NULL AND seat_id IS NULL)
                    OR
                    (table_id IS NOT NULL AND seat_id IS NULL)
                    OR
                    (table_id IS NULL AND seat_id IS NOT NULL)
    ))
)
        )
        ",
    )
    .execute(&pool)
    .await?;

    // Migrate existing users table
    migrate_users_table(&pool).await?;

    // Insert sample data
    seed_data(&pool).await?;

    Ok(pool)
}

// Seed sample data
async fn seed_data(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // Admin user
    sqlx::query(
        "
        INSERT INTO users (username, role)
        VALUES ('admin', 'admin')
        ON CONFLICT(username) DO NOTHING
        ",
    )
    .execute(pool)
    .await?;

    // Sample room
    sqlx::query(
        "
        INSERT INTO rooms (name)
        VALUES ('Computer Science Room')
        ON CONFLICT(name) DO NOTHING
        ",
    )
    .execute(pool)
    .await?;

    let room_id: i64 =
        sqlx::query_scalar("SELECT id FROM rooms WHERE name = 'Computer Science Room'")
            .fetch_one(pool)
            .await?;

    // Tables
    for table_name in ["Table A", "Table B"] {
        sqlx::query(
            "
            INSERT INTO room_tables (room_id, name)
            VALUES (?, ?)
            ON CONFLICT(room_id, name) DO NOTHING
            ",
        )
        .bind(room_id)
        .bind(table_name)
        .execute(pool)
        .await?;
    }

    let table_a: i64 = sqlx::query_scalar(
        "SELECT id FROM room_tables
         WHERE room_id = ? AND name = 'Table A'",
    )
    .bind(room_id)
    .fetch_one(pool)
    .await?;

    let table_b: i64 = sqlx::query_scalar(
        "SELECT id FROM room_tables
         WHERE room_id = ? AND name = 'Table B'",
    )
    .bind(room_id)
    .fetch_one(pool)
    .await?;

    // Seats
    for table_id in [table_a, table_b] {
        for seat_name in ["Seat 1", "Seat 2"] {
            sqlx::query(
                "
                INSERT INTO seats (table_id, name)
                VALUES (?, ?)
                ON CONFLICT(table_id, name) DO NOTHING
                ",
            )
            .bind(table_id)
            .bind(seat_name)
            .execute(pool)
            .await?;
        }
    }

    let seat_a1: i64 = sqlx::query_scalar(
        "SELECT id FROM seats
         WHERE table_id = ? AND name = 'Seat 1'",
    )
    .bind(table_a)
    .fetch_one(pool)
    .await?;

    // Regular seat user
    sqlx::query(
        "
    INSERT INTO users (username, role, seat_id)
    VALUES ('rahman', 'user', ?)
    ON CONFLICT(username) DO UPDATE SET
        role = 'user',
        table_id = NULL,
        seat_id = excluded.seat_id
    ",
    )
    .bind(seat_a1)
    .execute(pool)
    .await?;

    // Regular table user
    sqlx::query(
        "
        INSERT INTO users (username, role, table_id)
        VALUES ('table_user', 'user', ?)
        ON CONFLICT(username) DO NOTHING
        ",
    )
    .bind(table_a)
    .execute(pool)
    .await?;

    // Sample group task
    sqlx::query(
        "
        INSERT INTO tasks (room_id, table_id, title, description)
        SELECT ?, ?, 'Complete Group Assignment',
               'Work together to complete the assignment'
        WHERE NOT EXISTS (
            SELECT 1 FROM tasks
            WHERE room_id = ?
            AND table_id = ?
            AND title = 'Complete Group Assignment'
        )
        ",
    )
    .bind(room_id)
    .bind(table_a)
    .bind(room_id)
    .bind(table_a)
    .execute(pool)
    .await?;

    // Sample individual task
    sqlx::query(
        "
        INSERT INTO tasks (room_id, seat_id, title, description)
        SELECT ?, ?, 'Complete Individual Exercise',
               'Complete the assigned individual exercise'
        WHERE NOT EXISTS (
            SELECT 1 FROM tasks
            WHERE room_id = ?
            AND seat_id = ?
            AND title = 'Complete Individual Exercise'
        )
        ",
    )
    .bind(room_id)
    .bind(seat_a1)
    .bind(room_id)
    .bind(seat_a1)
    .execute(pool)
    .await?;

    println!("Sample data created successfully!");

    Ok(())
}
