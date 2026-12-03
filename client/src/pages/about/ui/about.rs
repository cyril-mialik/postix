use yew::prelude::*;

use crate::{
    shared::ui::{intro::Intro, page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar},
};

#[function_component(About)]
pub fn about() -> Html {
    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <Intro
                classes="page__intro"
                subtitle="A home for ideas."
                title="POSTIX"
                description="Share quick thoughts, publish thoughtful stories, and discover perspectives worth your time"
            />
        </Page>
    }
}
