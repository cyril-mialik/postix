use yew::prelude::*;

use crate::{
    features::auth::SignUpForm,
    shared::ui::{page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar},
};

#[function_component(SignUp)]
pub fn sign_up() -> Html {
    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <SignUpForm />
        </Page>
    }
}
