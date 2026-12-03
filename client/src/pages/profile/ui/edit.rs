use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::*;

use postix_core::user::UserResponse;

use crate::{
    app::Route,
    entities::user::user_api,
    features::{auth::AuthContext, edit_profile::EditProfileForm},
    shared::ui::{block::Block, intro::Intro, page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar},
};

#[function_component(ProfileEdit)]
pub fn profile_edit() -> Html {
    let auth = use_context::<AuthContext>().expect("AuthContext not found");
    let navigator = use_navigator().expect("Navigator not found");
    let user = use_state(|| None::<UserResponse>);
    let error = use_state(|| None::<String>);
    let loading = use_state(|| true);

    {
        let user = user.clone();
        let error = error.clone();
        let loading = loading.clone();
        let auth = auth.clone();
        use_effect_with(auth.is_ready, move |_| {
            user.set(None);
            error.set(None);
            loading.set(true);
            if auth.is_ready {
                spawn_local(async move {
                    match auth
                        .with_refresh(|token| async move { user_api::get_me(&token).await })
                        .await
                    {
                        Ok(profile) => user.set(Some(profile)),
                        Err(message) => error.set(Some(message.to_string())),
                    }
                    loading.set(false);
                });
            } else {
                loading.set(false);
            }
            || ()
        });
    }

    let on_cancel = {
        let navigator = navigator.clone();
        Callback::from(move |_| navigator.push(&Route::Profile))
    };
    let on_saved = {
        let user = user.clone();
        let navigator = navigator.clone();
        Callback::from(move |updated: UserResponse| {
            user.set(Some(updated));
            navigator.push(&Route::Profile);
        })
    };

    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <Intro
                classes="page__intro"
                subtitle="Your account"
                title="Edit profile"
                description="Update the details associated with your Postix account."
            />
            if *loading {
                <Block><p role="status">{"Loading profile..."}</p></Block>
            }
            if let Some(message) = &*error {
                <Block classes="profile__error block--error">
                    <p role="alert">{message}</p>
                </Block>
            }
            if let Some(user) = &*user {
                <Block>
                    <EditProfileForm
                        user={user.clone()}
                        on_saved={on_saved.clone()}
                        on_cancel={on_cancel.clone()}
                    />
                </Block>
            }
        </Page>
    }
}
