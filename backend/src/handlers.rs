use axum::{Json, extract::{State, Path}};
use sqlx::SqlitePool;
use shared::{Todo, CreateTodo, UpdateTodo};
use macros::validated_query;

#[validated_query]
pub async fn get_todos(State(pool): State<SqlitePool>) -> Json<Vec<Todo>> {
    let todos = sqlx::query_as::<_, Todo>(
        "SELECT id, title, completed FROM todos"
    )
        .fetch_all(&pool)
        .await
        .unwrap();

    Json(todos)
}

pub async fn create_todo(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateTodo>,
) -> Json<Todo> {
    println!("Received create request: {payload:?}");

    let result = sqlx::query(
        "INSERT INTO todos (title, completed) VALUES (?, ?)"
    )
        .bind(&payload.title)
        .bind(false)
        .execute(&pool)
        .await
        .unwrap();

    let id = result.last_insert_rowid() as u32;

    let todo = Todo {
        id,
        title: payload.title,
        completed: false,
    };

    println!("Created todo: {todo:?}");

    Json(todo)
}

pub async fn update_todo(
    State(pool): State<SqlitePool>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateTodo>,
) -> Json<Todo> {
    println!("Update todo {id} with {payload:?}");

    if let Some(title) = &payload.title {
        sqlx::query("UPDATE todos SET title = ? WHERE id = ?")
            .bind(title)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }

    if let Some(completed) = payload.completed {
        sqlx::query("UPDATE todos SET completed = ? WHERE id = ?")
            .bind(completed)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }

    let todo = sqlx::query_as::<_, Todo>(
        "SELECT id, title, completed FROM todos WHERE id = ?"
    )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

    Json(todo)
}