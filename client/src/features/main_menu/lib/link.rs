use yew::prelude::{Html, html};
use yew_router::prelude::*;

use crate::features::main_menu::MenuLink;
use crate::shared::link::Link;

pub fn render_link<R>(item: MenuLink<R>) -> Html
where
    R: Routable + PartialEq + Clone + 'static,
{
    html! {
        <Link<R> classes="main-menu__link" key={item.id} to={item.to}>
            { html! { item.name } }
        </Link<R>>
    }
}
