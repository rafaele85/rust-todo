use std::sync::{Arc, Mutex};
use axum::{Router, routing::get};
use shared::Todo;
use tokio::net::TcpListener;

type TodoStore = Arc<Mutex<Vec<Todo>>>;

#[tokio::main]
async fn main() {
    let _store: TodoStore = Arc::new(Mutex::new(Vec::new()));

    let app: Router = Router::new()
        .route("/", get(|| async { "Todo API" }));

    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}