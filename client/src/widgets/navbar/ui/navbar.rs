use yew::prelude::*;

use crate::features::auth::AuthContext;
use crate::shared::lib::link::create_link;
use crate::shared::ui::menu::Menu;
use crate::widgets::navbar::config::navbar::{AUTH_NAVIGATION, UNANUTH_ACTION, UNAUTH_NAVIGATION};

#[derive(Properties, PartialEq)]
pub struct NavbarProps {
    #[prop_or_default]
    pub classes: Classes,
}

#[function_component(Navbar)]
pub fn navbar(props: &NavbarProps) -> Html {
    let auth = use_context::<AuthContext>().expect("AuthContext not found");
    let is_authenticated = auth.is_authenticated();
    let link = |item| create_link(item, Some(classes!("navbar__link")));

    let auth_navigation = AUTH_NAVIGATION
        .into_iter()
        .map(|item| link(item))
        .collect::<Html>();

    let unauth_navigation = UNAUTH_NAVIGATION
        .into_iter()
        .map(|item| link(item))
        .collect::<Html>();

    let unauth_action = UNANUTH_ACTION
        .into_iter()
        .map(|item| link(item))
        .collect::<Html>();

    html! {
        <nav class={classes!("navbar", props.classes.clone())}>
            <Menu classes="navbar__navigation">
                if is_authenticated {
                    {auth_navigation}
                } else {
                    {unauth_navigation}
                }
            </Menu>

            <Menu classes="navbar__actions">
                if !is_authenticated {
                    {unauth_action}
                }
            </Menu>
        </nav>
    }
}
