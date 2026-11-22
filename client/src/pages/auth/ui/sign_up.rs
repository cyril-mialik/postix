use yew::prelude::*;

use crate::{
    features::auth::SignUpForm,
    features::main_menu::MainMenu,
    shared::{body::Body, wrapper::Wrapper},
};

#[function_component(SignUp)]
pub fn sign_up() -> Html {
    html! {
        <Wrapper classes="page">
            <MainMenu classes="page__head" />
            <Body classes="page__body">
                <SignUpForm />
            </Body>
        </Wrapper>
    }
}
