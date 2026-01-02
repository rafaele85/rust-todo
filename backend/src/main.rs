use std::sync::{Arc, Mutex};
use axum::{Router, routing::get};
use shared::Todo;

type TodoStore = Arc<Mutex<Vec<Todo>>>;

#[tokio::main]
async fn main() {
    let _store: TodoStore = Arc::new(Mutex::new(Vec::new()));

    let _app: Router = Router::new()
        .route("/", get(|| async { "Todo API" }));

    println!("Server ready!");
}