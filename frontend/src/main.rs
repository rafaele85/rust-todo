use yew::prelude::*;
use shared::Todo;

#[function_component(App)]
fn app() -> Html {
    let todos = use_state(|| vec![
        Todo { id: 1, title: "Learn Rust".to_string(), completed: false },
        Todo { id: 2, title: "Build Todo App".to_string(), completed: true },
    ]);

    html! {
        <div>
            <h1>{ "Rust Todo App" }</h1>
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