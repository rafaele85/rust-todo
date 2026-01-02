use yew::prelude::*;
use shared::Todo;
use crate::styles::{list_style, item_style, item_completed_style};

#[derive(Properties)]
pub struct TodoListProps {
    pub todos: Vec<Todo>,
    pub on_toggle: Callback<u32>,
}

impl PartialEq for TodoListProps {
    fn eq(&self, other: &Self) -> bool {
        self.todos == other.todos
    }
}

#[function_component(TodoList)]
pub fn todo_list(props: &TodoListProps) -> Html {
    html! {
        <ul class={list_style()}>
            {
                props.todos.iter().map(|todo| {
                    let on_toggle = props.on_toggle.clone();
                    let todo_id = todo.id;

                    let onclick = Callback::from(move |_| {
                        on_toggle.emit(todo_id);
                    });

                    let mut classes = item_style();
                    if todo.completed {
                        classes.extend(item_completed_style());
                    }

                    html! {
                        <li class={classes} {onclick}>
                            { &todo.title }
                        </li>
                    }
                }).collect::<Html>()
            }
        </ul>
    }
}