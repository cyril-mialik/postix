use yew::prelude::*;

use crate::{
    features::{
        auth::AuthContext,
        main_menu::{AUTH_MAIN_MENU, UNANUTH_ACTION_MENU, UNAUTH_MAIN_MENU, render_link},
    },
    shared::block::{Block, Tag},
};

#[derive(Properties, PartialEq)]
pub struct MainMenuProps {
    #[prop_or_default]
    pub classes: Classes,
}

#[function_component(MainMenu)]
pub fn main_menu(props: &MainMenuProps) -> Html {
    let auth = use_context::<AuthContext>().expect("AuthContext not found");
    let is_authenticated = auth.is_authenticated();

    html! {
        <Block tag={Tag::Menu} classes={classes!("main-menu", props.classes.clone())}>
            <div class="main-menu__pages">
                if is_authenticated {
                    {AUTH_MAIN_MENU.into_iter().map(|item| { render_link(item) }).collect::<Html>()}
                } else {
                    {UNAUTH_MAIN_MENU.into_iter().map(|item| { render_link(item) }).collect::<Html>()}
                }
            </div>
            <div class="main-menu__actions">
                if !is_authenticated {
                    {UNANUTH_ACTION_MENU.into_iter().map(|item| { render_link(item) }).collect::<Html>()}
                }
            </div>
        </Block>
    }
}
