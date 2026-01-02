use axum::{Router, routing::{get, post, put}};
use tokio::net::TcpListener;
use tower_http::cors::{CorsLayer, Any};
use sqlx::sqlite::SqlitePool;

mod handlers;
use handlers::{get_todos, create_todo, update_todo};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let pool = SqlitePool::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "Todo API" }))
        .route("/todos", get(get_todos))
        .route("/todos", post(create_todo))
        .route("/todos/:id", put(update_todo))
        .layer(cors)
        .with_state(pool);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}