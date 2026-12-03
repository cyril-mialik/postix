use yew::prelude::*;
use yew_router::prelude::*;

use crate::{
    app::Route,
    features::create_post::CreatePostForm,
    shared::ui::{intro::Intro, page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar},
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
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <div class="create-post-page__content">
                <Intro
                    classes="page__intro"
                    subtitle="New story"
                    title="Write for Postix"
                    description="Share a quick thought or take the time to tell the whole story."
                />
                <CreatePostForm {on_created} />
            </div>
        </Page>
    }
}
