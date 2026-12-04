use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::{
    app::Route,
    features::auth::{AuthContext, auth_api, use_auth_form},
    shared::ui::{
        block::Block,
        button::{Button, ButtonType},
        container::Container,
        footer::Footer,
        header::Header,
        input::{Input, InputType},
    },
};

#[function_component(SignUpForm)]
pub fn sign_up_form() -> Html {
    let auth = use_context::<AuthContext>().expect("AuthContext not found");
    let navigator = use_navigator().unwrap();
    let form = use_auth_form();

    let on_submit = {
        let state = form.state.clone();
        let on_loading = form.on_loading.clone();
        let on_error = form.on_error.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            if state.loading {
                return;
            }

            let email = state.email.clone();
            let password = state.password.clone();

            let on_loading = on_loading.clone();
            let on_error = on_error.clone();

            let navigator = navigator.clone();
            let auth = auth.clone();

            on_loading.emit(true);
            on_error.emit(None);

            spawn_local(async move {
                match auth_api::sign_up(email, password).await {
                    Ok(token) => {
                        auth.login.emit(token);
                        navigator.push(&Route::Home);
                    }
                    Err(err) => {
                        on_error.emit(Some(err));
                    }
                }

                on_loading.emit(false);
            });
        })
    };

    html! {
        <Block classes="auth-form">
            <form class="auth-form__form" onsubmit={on_submit}>
                <Header classes="auth-form__header">
                    <h2 class="auth-form__subtitle">{"Join the conversation"}</h2>
                    <h1 class="auth-form__title">{"Create your account"}</h1>
                    <p class="auth-form__description">
                        {"Write, discover, and follow the ideas that matter to you."}
                    </p>
                </Header>

                <Container classes="auth-form__fields">
                    <Input
                        id="sign-up-email"
                        classes="auth-form__email-field"
                        name="email"
                        label="Email"
                        input_type={InputType::Email}
                        value={form.state.email.clone()}
                        placeholder="you@example.com"
                        autocomplete="email"
                        required={true}
                        disabled={form.state.loading}
                        on_change={form.on_email}
                    />

                    <Input
                        id="sign-up-password"
                        classes="auth-form__password-field"
                        name="password"
                        label="Password"
                        input_type={InputType::Password}
                        value={form.state.password.clone()}
                        placeholder="At least 8 characters"
                        autocomplete="new-password"
                        required={true}
                        disabled={form.state.loading}
                        min_length={8}
                        max_length={128}
                        on_change={form.on_password}
                    />

                    if let Some(err) = &form.state.error {
                        <p class="auth-form__error" role="alert" aria-live="polite">{ err }</p>
                    }

                    <Button
                        label={if form.state.loading { "Creating account..." } else { "Create account" }}
                        button_type={ButtonType::Submit}
                        disabled={form.state.loading}
                        classes="auth-form__submit"
                    />
                </Container>

                <Footer classes="auth-form__footer">
                    <span>{"Already have an account?"}</span>
                    <Link<Route> to={Route::SignIn} classes="auth-form__link">
                        {"Sign in"}
                    </Link<Route>>
                </Footer>
            </form>
        </Block>
    }
}
