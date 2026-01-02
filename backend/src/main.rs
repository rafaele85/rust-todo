use std::sync::{Arc, Mutex};
use axum::{Router, routing::get, Json, extract::State};
use tokio::net::TcpListener;
use shared::Todo;

type TodoStore = Arc<Mutex<Vec<Todo>>>;

async fn get_todos(State(store): State<TodoStore>) -> Json<Vec<Todo>> {
    let todos = store.lock().unwrap();
    Json(todos.clone())
}

#[tokio::main]
async fn main() {
    let store: TodoStore = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/", get(|| async { "Todo API" }))
        .route("/todos", get(get_todos))
        .with_state(store);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}