use yew::prelude::*;
use gloo_net::http::Request;
use shared::{Todo, CreateTodo};

mod styles;
use styles::{container_style, title_style, input_container_style,
             input_style, list_style, item_style};

mod components;
mod api;

use components::Button;

#[function_component(App)]
fn app() -> Html {
    let todos = use_state(|| Vec::<Todo>::new());
    let input_value = use_state(|| String::new());

    // Fetch todos on component mount
    {
        let todos = todos.clone();
        use_effect_with((), move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                let fetched_todos = Request::get("http://127.0.0.1:3000/todos")
                    .send()
                    .await
                    .unwrap()
                    .json::<Vec<Todo>>()
                    .await
                    .unwrap();
                todos.set(fetched_todos);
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
                    let new_todo = CreateTodo { title };

                    let created_todo = Request::post("http://127.0.0.1:3000/todos")
                        .json(&new_todo)
                        .unwrap()
                        .send()
                        .await
                        .unwrap()
                        .json::<Todo>()
                        .await
                        .unwrap();

                    let mut new_todos = (*todos).clone();
                    new_todos.push(created_todo);
                    todos.set(new_todos);
                    input_value.set(String::new());
                });
            }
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
            <ul class={list_style()}>
                {
                    todos.iter().map(|todo| {
                        html! {
                            <li class={item_style()}>{ &todo.title }</li>
                        }
                    }).collect::<Html>()
                }
            </ul>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}