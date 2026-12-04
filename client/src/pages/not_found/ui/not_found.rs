use yew::prelude::*;

use crate::{
    shared::ui::{container::Container, intro::Intro, page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar},
};

#[function_component(NotFound)]
pub fn not_found() -> Html {
    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <Container classes="page__not-found">
                <Intro
                    classes="page__intro"
                    subtitle="No such page"
                    title="POSTIX"
                    description="The page you are looking for does not exist. Please check the URL and try again."
                />
            </Container>
        </Page>
    }
}
