use yew::prelude::*;
use shared::Todo;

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
        <div>
            <h1>{ "Rust Todo App" }</h1>
            <div>
                <input
                    type="text"
                    value={(*input_value).clone()}
                    oninput={on_input}
                    placeholder="New todo..."
                />
                <button>{ "Add" }</button>
            </div>
            <ul>
                {
                    todos.iter().map(|todo| {
                        html! {
                            <li>{ &todo.title }</li>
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