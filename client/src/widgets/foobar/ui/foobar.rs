use yew::prelude::*;

use crate::shared::ui::copyright::Copyright;

#[derive(Properties, PartialEq)]
pub struct FoobarProps {
    #[prop_or_default]
    pub classes: Classes,
}

#[function_component(Foobar)]
pub fn foobar(props: &FoobarProps) -> Html {
    html! {
        <div class={classes!("foobar", props.classes.clone())}>
            <Copyright />
        </div>
    }
}
