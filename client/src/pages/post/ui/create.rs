use yew::prelude::*;
use yew_router::prelude::*;

use crate::{
    app::Route,
    features::create_post::CreatePostForm,
    features::main_menu::MainMenu,
    shared::{body::Body, intro::Intro, wrapper::Wrapper},
};
use postix_core::post::PostPublicationStatus;

#[function_component(PostCreate)]
pub fn post_create() -> Html {
    let navigator = use_navigator().expect("Navigator not found");
    let on_created = Callback::from(move |status| {
        if status == PostPublicationStatus::Draft {
            navigator.push(&Route::Profile);
        } else {
            navigator.push(&Route::Home);
        }
    });

    html! {
        <Wrapper classes="page create-post-page">
            <MainMenu classes="page__head" />
            <Body classes="page__body create-post-page__body">
                <div class="create-post-page__content">
                    <Intro
                        classes="page__intro"
                        subtitle="NEW STORY"
                        title="Write for Postix"
                        description="Share a quick thought or take the time to tell the whole story."
                    />
                    <CreatePostForm {on_created} />
                </div>
            </Body>
        </Wrapper>
    }
}
