use yew::prelude::*;
use shared::Todo;
use crate::styles::{list_style, item_style};

#[derive(Properties)]
pub struct TodoListProps {
    pub todos: Vec<Todo>,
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
                    html! {
                        <li class={item_style()}>{ &todo.title }</li>
                    }
                }).collect::<Html>()
            }
        </ul>
    }
}