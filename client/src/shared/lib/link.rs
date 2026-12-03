use yew::{
    Classes, classes,
    prelude::{Html, html},
};
use yew_router::prelude::*;

use crate::shared::model::link::Link as SharedLink;
use crate::shared::ui::link::Link as UiLink;

pub fn create_link<R>(link: SharedLink<R>, link_classes: Option<Classes>) -> Html
where
    R: Routable + PartialEq + Clone + 'static,
{
    let classes = match link_classes {
        Some(classes) => classes!("link", classes),
        None => classes!("link"),
    };

    html! {
        <UiLink<R> {classes} key={link.id} to={link.to}>
            { html! { link.name } }
        </UiLink<R>>
    }
}
