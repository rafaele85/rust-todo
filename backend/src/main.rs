use std::sync::{Arc, Mutex};
use axum::{Router, routing::{get, post}, Json, extract::State};
use tokio::net::TcpListener;
use tower_http::cors::{CorsLayer, Any};
use shared::{Todo, CreateTodo};

type TodoStore = Arc<Mutex<Vec<Todo>>>;

async fn get_todos(State(store): State<TodoStore>) -> Json<Vec<Todo>> {
    let todos = store.lock().unwrap();
    Json(todos.clone())
}

async fn create_todo(
    State(store): State<TodoStore>,
    Json(payload): Json<CreateTodo>,
) -> Json<Todo> {
    println!("Received create request: {:?}", payload);

    let mut todos = store.lock().unwrap();
    let id = todos.len() as u32 + 1;

    let todo = Todo {
        id,
        title: payload.title,
        completed: false,
    };

    println!("Created todo: {:?}", todo);

    todos.push(todo.clone());
    Json(todo)
}

#[tokio::main]
async fn main() {
    let store: TodoStore = Arc::new(Mutex::new(Vec::new()));

    let cors = CorsLayer::new().allow_origin(Any).allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "Todo API" }))
        .route("/todos", get(get_todos))
        .route("/todos", post(create_todo))
        .layer(cors)
        .with_state(store);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}