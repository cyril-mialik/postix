use yew::prelude::*;

use crate::{
    features::auth::SignInForm,
    features::main_menu::MainMenu,
    shared::{body::Body, wrapper::Wrapper},
};

#[function_component(SignIn)]
pub fn sign_in() -> Html {
    html! {
        <Wrapper classes="page">
            <MainMenu classes="page__head" />
            <Body classes="page__body">
                <SignInForm />
            </Body>
        </Wrapper>
    }
}

