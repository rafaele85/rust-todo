use std::sync::{Arc, Mutex};
use shared::Todo;

type TodoStore = Arc<Mutex<Vec<Todo>>>;

#[tokio::main]
async fn main() {
    let _store: TodoStore = Arc::new(Mutex::new(Vec::new()));

    println!("Store initialized!");
}