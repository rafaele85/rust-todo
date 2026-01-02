use yew::prelude::*;
use shared::{Todo, UpdateTodo};

mod api;
mod styles;
use styles::{container_style, title_style, input_container_style, input_style};

mod components;
use components::{Button, TodoList};

#[function_component(App)]
fn app() -> Html {
    let todos = use_state(|| Vec::<Todo>::new());
    let input_value = use_state(|| String::new());

    // Fetch todos on component mount
    {
        let todos = todos.clone();
        use_effect_with((), move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                match api::fetch_todos().await {
                    Ok(fetched_todos) => todos.set(fetched_todos),
                    Err(e) => {
                        web_sys::console::error_1(&format!("Failed to fetch todos: {e:?}").into());
                    }
                }
            });
            || ()
        });
    }

    let on_input = {
        let input_value = input_value.clone();
        Callback::from(move |e: InputEvent| {
            let target = e.target_dyn_into::<web_sys::HtmlInputElement>();
            if let Some(input) = target {
                input_value.set(input.value());
            }
        })
    };

    let on_add = {
        let todos = todos.clone();
        let input_value = input_value.clone();
        Callback::from(move |_| {
            let title = (*input_value).trim().to_string();
            if !title.is_empty() {
                let todos = todos.clone();
                let input_value = input_value.clone();

                wasm_bindgen_futures::spawn_local(async move {
                    match api::create_todo(title).await {
                        Ok(created_todo) => {
                            let mut new_todos = (*todos).clone();
                            new_todos.push(created_todo);
                            todos.set(new_todos);
                            input_value.set(String::new());
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to create todo: {e:?}").into());
                        }
                    }
                });
            }
        })
    };

    let on_toggle = {
        let todos = todos.clone();
        Callback::from(move |todo_id: u32| {
            let todos = todos.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let current_todos = (*todos).clone();
                let todo = current_todos.iter().find(|t| t.id == todo_id);

                if let Some(todo) = todo {
                    let updated = UpdateTodo {
                        title: None,
                        completed: Some(!todo.completed),
                    };

                    match api::update_todo(todo_id, updated).await {
                        Ok(updated_todo) => {
                            let mut new_todos = current_todos;
                            if let Some(pos) = new_todos.iter().position(|t| t.id == todo_id) {
                                new_todos[pos] = updated_todo;
                            }
                            todos.set(new_todos);
                        }
                        Err(e) => {
                            web_sys::console::error_1(&format!("Failed to update todo: {e:?}").into());
                        }
                    }
                }
            });
        })
    };

    html! {
        <div class={container_style()}>
            <h1 class={title_style()}>{ "Rust Todo App" }</h1>
            <div class={input_container_style()}>
                <input
                    class={input_style()}
                    type="text"
                    value={(*input_value).clone()}
                    oninput={on_input}
                    placeholder="New todo..."
                />
                <Button onclick={on_add}>{ "Add" }</Button>
            </div>
            <TodoList todos={(*todos).clone()} on_toggle={on_toggle} />
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}