use yew::prelude::*;

use crate::{
    features::main_menu::MainMenu,
    shared::{body::Body, intro::Intro, wrapper::Wrapper},
    widgets::post_feed::PostFeed,
};

#[function_component(Home)]
pub fn home() -> Html {
    html! {
        <Wrapper classes="page">
            <MainMenu classes="page__head" />
            <Body classes="page__body">
                <Intro
                    classes="page__intro"
                    subtitle="POSTIX JOURNAL"
                    title="Ideas worth sharing."
                    description="Short thoughts and long-form stories, all in one place."
                />
                <PostFeed />
            </Body>
        </Wrapper>
    }
}
