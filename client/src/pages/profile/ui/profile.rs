use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::*;

use postix_core::{
    post::{PostPublicationStatus, PostResponse},
    user::UserResponse,
};

use crate::{
    app::Route,
    entities::{
        post::{PostCard, post_api},
        user::user_api,
    },
    features::auth::{AuthContext, auth_api},
    shared::ui::{
        block::Block, button::Button, confirm_dialog::ConfirmDialog, container::Container,
        intro::Intro, page::Page,
    },
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar},
};

const PAGE_SIZE: usize = 20;

#[function_component(Profile)]
pub fn profile() -> Html {
    let auth = use_context::<AuthContext>().expect("AuthContext not found");
    let navigator = use_navigator().expect("Navigator not found");
    let user = use_state(|| None::<UserResponse>);
    let posts = use_state(Vec::<PostResponse>::new);
    let offset = use_state(|| 0_usize);
    let has_more = use_state(|| false);
    let loading_more = use_state(|| false);
    let error = use_state(|| None::<String>);
    let loading = use_state(|| true);
    let active_tab = use_state(|| PostPublicationStatus::Published);
    let confirm_sign_out = use_state(|| false);
    let signing_out = use_state(|| false);

    {
        let user = user.clone();
        let posts = posts.clone();
        let offset = offset.clone();
        let has_more = has_more.clone();
        let error = error.clone();
        let loading = loading.clone();
        let auth = auth.clone();
        let status = *active_tab;
        use_effect_with((auth.is_ready, status), move |_| {
            loading.set(true);
            posts.set(Vec::new());
            offset.set(0);
            has_more.set(false);
            error.set(None);
            if auth.is_ready {
                spawn_local(async move {
                    let profile_result = auth
                        .with_refresh(|token| async move { user_api::get_me(&token).await })
                        .await;
                    match profile_result {
                        Ok(profile) => {
                            user.set(Some(profile));
                            let result = auth
                                .with_refresh(|token| async move {
                                    post_api::get_my_posts(&token, 0, status).await
                                })
                                .await;
                            match result {
                                Ok(result) => {
                                    has_more.set(result.len() == PAGE_SIZE);
                                    offset.set(result.len());
                                    posts.set(result);
                                }
                                Err(message) => error.set(Some(message.to_string())),
                            }
                        }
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

    let on_load_more = {
        let posts = posts.clone();
        let offset = offset.clone();
        let has_more = has_more.clone();
        let loading_more = loading_more.clone();
        let error = error.clone();
        let auth = auth.clone();
        let status = *active_tab;
        Callback::from(move |_| {
            if !*has_more || *loading_more || !auth.is_authenticated() {
                return;
            }

            loading_more.set(true);
            let current_offset = *offset;
            let posts = posts.clone();
            let offset = offset.clone();
            let has_more = has_more.clone();
            let loading_more = loading_more.clone();
            let error = error.clone();
            let auth = auth.clone();

            spawn_local(async move {
                let result = auth
                    .with_refresh(|token| async move {
                        post_api::get_my_posts(&token, current_offset, status).await
                    })
                    .await;
                match result {
                    Ok(result) => {
                        let count = result.len();
                        has_more.set(count == PAGE_SIZE);
                        let mut updated = (*posts).clone();
                        updated.extend(result);
                        posts.set(updated);
                        offset.set(current_offset + count);
                        error.set(None);
                    }
                    Err(message) => error.set(Some(message.to_string())),
                }
                loading_more.set(false);
            });
        })
    };

    let on_select_tab = {
        let active_tab = active_tab.clone();
        Callback::from(move |status: PostPublicationStatus| active_tab.set(status))
    };
    let on_published_tab = {
        let on_select_tab = on_select_tab.clone();
        Callback::from(move |_| on_select_tab.emit(PostPublicationStatus::Published))
    };
    let on_draft_tab = Callback::from(move |_| on_select_tab.emit(PostPublicationStatus::Draft));

    let on_edit_profile = {
        let navigator = navigator.clone();
        Callback::from(move |_| navigator.push(&Route::EditProfile))
    };
    let on_open_sign_out = {
        let confirm_sign_out = confirm_sign_out.clone();
        Callback::from(move |_| confirm_sign_out.set(true))
    };
    let on_cancel_sign_out = {
        let confirm_sign_out = confirm_sign_out.clone();
        Callback::from(move |_| confirm_sign_out.set(false))
    };
    let on_confirm_sign_out = {
        let auth = auth.clone();
        let confirm_sign_out = confirm_sign_out.clone();
        let signing_out = signing_out.clone();
        let error = error.clone();
        Callback::from(move |_| {
            if *signing_out {
                return;
            }
            signing_out.set(true);
            error.set(None);
            let auth = auth.clone();
            let confirm_sign_out = confirm_sign_out.clone();
            let signing_out = signing_out.clone();
            let error = error.clone();
            spawn_local(async move {
                match auth_api::sign_out().await {
                    Ok(()) => auth.logout.emit(()),
                    Err(message) => {
                        error.set(Some(message));
                        confirm_sign_out.set(false);
                    }
                }
                signing_out.set(false);
            });
        })
    };

    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <Container>
                <Intro
                    classes="page__intro"
                    subtitle="Your account"
                    title="Profile"
                    description="Manage your account and keep track of your published stories and drafts."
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
                    <Block classes="profile__card">
                        <div class="profile__actions">
                            <Button
                                classes="action--green"
                                onclick={on_edit_profile}
                                label="Edit profile"
                            >
                            </Button>
                            <Button
                                classes="profile__sign-out action--red"
                                disabled={*signing_out}
                                onclick={on_open_sign_out}
                                label="Sign out"
                            />
                        </div>
                        if let Some(avatar) = &user.avatar {
                            <img class="profile__avatar" src={avatar.clone()} alt="" />
                        } else {
                            <div class="profile__avatar" aria-hidden="true">
                                {user.username.chars().next().unwrap_or('P').to_uppercase().to_string()}
                            </div>
                        }
                        <div class="profile__identity">
                            <h2>{format!("@{}", user.username)}</h2>
                            <p>{user.email.clone()}</p>
                            if user.first_name.is_some() || user.last_name.is_some() {
                                <p>{format!("{} {}", user.first_name.as_deref().unwrap_or(""), user.last_name.as_deref().unwrap_or("")).trim().to_owned()}</p>
                            }
                        </div>
                        <dl class="profile__stats">
                            <div><dt>{"Stories"}</dt><dd>{user.posts_count}</dd></div>
                            <div><dt>{"Reads"}</dt><dd>{user.total_views_count}</dd></div>
                            <div><dt>{"Followers"}</dt><dd>{user.followers_count}</dd></div>
                            <div><dt>{"Following"}</dt><dd>{user.following_count}</dd></div>
                        </dl>
                    </Block>
                    <section class="profile__stories" aria-labelledby="profile-stories-heading">
                        <Block classes="profile__stories-header">
                            <h2 id="profile-stories-heading">{"Your stories"}</h2>
                            <div class="profile__tabs" role="tablist" aria-label="Your stories">
                                <button
                                    type="button"
                                    role="tab"
                                    aria-selected={if *active_tab == PostPublicationStatus::Published { "true" } else { "false" }}
                                    class={classes!(
                                        "profile__tab",
                                        if *active_tab == PostPublicationStatus::Published { "action--active" } else { "" }
                                    )}
                                    onclick={on_published_tab}
                                >
                                    {"Published"}
                                </button>
                                <button
                                    type="button"
                                    role="tab"
                                    aria-selected={if *active_tab == PostPublicationStatus::Draft { "true" } else { "false" }}
                                    class={classes!(
                                        "profile__tab",
                                        if *active_tab == PostPublicationStatus::Draft { "action--active" } else { "" }
                                    )}
                                    onclick={on_draft_tab}
                                >
                                    {"Draft"}
                                </button>
                            </div>
                        </Block>
                        if !*loading && posts.is_empty() && error.is_none() {
                            <Block classes="profile__stories-empty">
                                <p>{if *active_tab == PostPublicationStatus::Published {
                                    "You haven't published any stories yet."
                                } else {
                                    "You don't have any drafts yet."
                                }}</p>
                            </Block>
                        } else {
                            {for posts.iter().cloned().map(|post| html! {
                                <PostCard post={post.clone()} key={post.id.to_string()} />
                            })}
                        }
                        if *has_more {
                            <button
                                type="button"
                                disabled={*loading_more}
                                onclick={on_load_more}
                            >
                                {if *loading_more { "Loading..." } else { "Load more stories" }}
                            </button>
                        }
                    </section>
                    if *confirm_sign_out {
                        <ConfirmDialog
                            title="Sign out?"
                            message="You will need to sign in again to access your profile."
                            confirm_label="Sign out"
                            confirm_classes="action--red"
                            busy={*signing_out}
                            on_confirm={on_confirm_sign_out}
                            on_cancel={on_cancel_sign_out}
                        />
                    }
                }
            </Container>
        </Page>
    }
}
