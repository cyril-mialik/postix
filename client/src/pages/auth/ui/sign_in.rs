use yew::prelude::*;

use crate::{
    features::auth::SignInForm,
    shared::ui::{container::Container, page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar},
};

#[function_component(SignIn)]
pub fn sign_in() -> Html {
    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <Container classes="page__sign-in">
                <SignInForm />
            </Container>
        </Page>
    }
}
