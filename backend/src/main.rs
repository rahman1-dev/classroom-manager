mod db;
mod routes;
mod middleware;

use axum::{
    http::{header, HeaderName, Method},
    routing::get,
    Router,
};

use sqlx::SqlitePool;
use tower_http::cors::CorsLayer;

async fn home() -> &'static str {
    "Welcome to ClassRoom Manager API!"
}

fn build_app(pool: SqlitePool) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(
            "http://localhost:5173"
                .parse::<axum::http::HeaderValue>()
                .unwrap()
        )
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            HeaderName::from_static("x-user-id"),
        ]);

    Router::new()
        .route("/", get(home))
        .merge(routes::room::room_routes())
        .merge(routes::table::table_routes())
        .merge(routes::seat::seat_routes())
        .merge(routes::task::task_routes())
        .merge(routes::subtask::subtask_routes())
        .merge(routes::auth::auth_routes())
        .layer(cors)
        .with_state(pool)
}

#[tokio::main]
async fn main() {
    let pool = db::init_db()
        .await
        .expect("Failed to initialize database");

    let app = build_app(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:5000")
        .await
        .unwrap();

    println!("Server running at http://localhost:5000");

    axum::serve(listener, app)
        .await
        .unwrap();
}


#[cfg(test)]
mod tests;