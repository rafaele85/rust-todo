use gloo_net::http::Request;
use shared::{Todo, CreateTodo, UpdateTodo};

const API_BASE: &str = "http://127.0.0.1:3000";

pub async fn fetch_todos() -> Result<Vec<Todo>, gloo_net::Error> {
    Request::get(&format!("{}/todos", API_BASE))
        .send()
        .await?
        .json::<Vec<Todo>>()
        .await
}

pub async fn create_todo(title: String) -> Result<Todo, gloo_net::Error> {
    let new_todo = CreateTodo { title };

    Request::post(&format!("{}/todos", API_BASE))
        .json(&new_todo)?
        .send()
        .await?
        .json::<Todo>()
        .await
}

pub async fn update_todo(id: u32, payload: UpdateTodo) -> Result<Todo, gloo_net::Error> {
    Request::put(&format!("{}/todos/{}", API_BASE, id))
        .json(&payload)?
        .send()
        .await?
        .json::<Todo>()
        .await
}