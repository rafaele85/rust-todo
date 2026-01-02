use yew::prelude::*;
use crate::styles::button_style;

#[derive(Properties, PartialEq)]
pub struct ButtonProps {
    pub onclick: Callback<MouseEvent>,
    pub children: Children,
}

#[function_component(Button)]
pub fn button(props: &ButtonProps) -> Html {
    html! {
        <button class={button_style()} onclick={props.onclick.clone()}>
            { props.children.iter().map(|i| html! { <li>{ i }</li> }).collect::<Html>() }
        </button>
    }
}