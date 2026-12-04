use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ContainerProps {
    #[prop_or_default]
    pub children: Children,

    #[prop_or_default]
    pub classes: Classes,
}

#[function_component(Container)]
pub fn container(props: &ContainerProps) -> Html {
    return html! {
        <div class={classes!("container", props.classes.clone())}>
            { for props.children.iter() }
        </div>
    };
}
