use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::*;

use postix_core::{post::PostResponse, user::UserResponse};

use crate::{
    app::Route,
    entities::{post::post_api, user::user_api},
    features::{auth::AuthContext, edit_post::EditPostForm, main_menu::MainMenu},
    shared::{block::Block, body::Body, intro::Intro, wrapper::Wrapper},
};

#[derive(Properties, PartialEq)]
pub struct PostEditProps {
    pub id: String,
}

#[function_component(PostEdit)]
pub fn post_edit(props: &PostEditProps) -> Html {
    let auth = use_context::<AuthContext>().expect("AuthContext not found");
    let navigator = use_navigator().expect("Navigator not found");
    let post = use_state(|| None::<PostResponse>);
    let error = use_state(|| None::<String>);
    let loading = use_state(|| true);

    {
        let post = post.clone();
        let error = error.clone();
        let loading = loading.clone();
        let auth = auth.clone();
        let id = props.id.clone();
        use_effect_with((auth.is_ready, id.clone()), move |_| {
            post.set(None);
            error.set(None);
            loading.set(true);
            if auth.is_ready {
                spawn_local(async move {
                    let result = auth
                        .with_refresh(|token| {
                            let id = id.clone();
                            async move { post_api::get_post(&token, &id).await }
                        })
                        .await;
                    match result {
                        Ok(result) => {
                            let result_author_id = result.author_id;
                            let profile_result = auth
                                .with_refresh(|token| async move { user_api::get_me(&token).await })
                                .await;
                            match profile_result {
                                Ok(UserResponse { id, .. }) if id == result_author_id => {
                                    post.set(Some(result));
                                }
                                Ok(_) => error.set(Some(
                                    "You can only edit stories that you created.".to_owned(),
                                )),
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

    let on_cancel = {
        let navigator = navigator.clone();
        let id = props.id.clone();
        Callback::from(move |_| navigator.push(&Route::Post { id: id.clone() }))
    };
    let on_saved = {
        let navigator = navigator.clone();
        let id = props.id.clone();
        Callback::from(move |_| navigator.push(&Route::Post { id: id.clone() }))
    };

    html! {
        <Wrapper classes="page create-post-page">
            <MainMenu classes="page__head" />
            <Body classes="page__body create-post-page__body">
                <div class="create-post-page__content">
                    <Intro
                        classes="page__intro"
                        subtitle="YOUR STORY"
                        title="Edit your story"
                        description="Make changes to your story and update it for your readers."
                    />
                    if *loading {
                        <Block><p role="status">{"Loading story..."}</p></Block>
                    }
                    if let Some(message) = &*error {
                        <Block classes="post-detail__error block--error">
                            <p role="alert">{message}</p>
                        </Block>
                    }
                    if let Some(post) = &*post {
                        <EditPostForm
                            post={post.clone()}
                            on_saved={on_saved.clone()}
                            on_cancel={on_cancel.clone()}
                        />
                    }
                </div>
            </Body>
        </Wrapper>
    }
}
