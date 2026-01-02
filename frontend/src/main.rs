mod styles;

use yew::prelude::*;
use shared::Todo;

use styles::{container_style, title_style, input_container_style,
             input_style, button_style, list_style, item_style};

#[function_component(App)]
fn app() -> Html {
    let todos = use_state(|| vec![
        Todo { id: 1, title: "Learn Rust".to_string(), completed: false },
        Todo { id: 2, title: "Build Todo App".to_string(), completed: true },
    ]);

    let input_value = use_state(|| String::new());

    let on_input = {
        let input_value = input_value.clone();
        Callback::from(move |e: InputEvent| {
            let target = e.target_dyn_into::<web_sys::HtmlInputElement>();
            if let Some(input) = target {
                input_value.set(input.value());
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
                <button class={button_style()}>{ "Add" }</button>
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