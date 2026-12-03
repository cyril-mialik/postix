use yew::prelude::*;

use crate::{
    shared::ui::{intro::Intro, page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar, post_feed::PostFeed},
};

#[function_component(Home)]
pub fn home() -> Html {
    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <Intro
                classes="page__intro"
                subtitle="Postix journal"
                title="Ideas worth sharing."
                description="Short thoughts and long-form stories, all in one place."
            />

            <PostFeed />
        </Page>
    }
}
