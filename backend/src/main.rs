use axum::{Router, routing::{get, post, put}};
use tokio::net::TcpListener;
use tower_http::cors::{CorsLayer, Any};

mod handlers;
use handlers::{TodoStore, get_todos, create_todo, update_todo};

#[tokio::main]
async fn main() {
    let store: TodoStore = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));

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
        .with_state(store);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}