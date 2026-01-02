use std::sync::{Arc, Mutex};
use axum::{Json, extract::{State, Path}};
use shared::{Todo, CreateTodo, UpdateTodo};

pub type TodoStore = Arc<Mutex<Vec<Todo>>>;

pub async fn get_todos(State(store): State<TodoStore>) -> Json<Vec<Todo>> {
    let todos = store.lock().unwrap();
    Json(todos.clone())
}

pub async fn create_todo(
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

pub async fn update_todo(
    State(store): State<TodoStore>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateTodo>,
) -> Json<Todo> {
    println!("Update todo {} with {:?}", id, payload);

    let mut todos = store.lock().unwrap();

    let todo = todos.iter_mut()
        .find(|t| t.id == id)
        .unwrap();

    if let Some(title) = payload.title {
        todo.title = title;
    }

    if let Some(completed) = payload.completed {
        todo.completed = completed;
    }

    Json(todo.clone())
}