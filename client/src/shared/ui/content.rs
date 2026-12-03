use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct BodyProps {
    #[prop_or_default]
    pub children: Children,

    #[prop_or_default]
    pub classes: Classes,
}

#[function_component(Content)]
pub fn content(props: &BodyProps) -> Html {
    html! {
        <section class={classes!("content", props.classes.clone())}>
            <div class="content__container">
                { props.children.clone() }
            </div>
        </section>
    }
}
