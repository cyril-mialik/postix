use yew::prelude::*;
use yew_router::prelude::*;

use crate::{
    features::auth::{GuestOnly, RequireAuth},
    pages::{
        about::About,
        auth::{SignIn, SignUp},
        home::Home,
        not_found::NotFound,
        post::{Post, PostCreate, PostEdit},
        profile::{Profile, ProfileEdit},
        search::Search,
    },
};

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/about")]
    About,

    #[at("/home")]
    Home,

    #[at("/search")]
    Search,

    #[at("/profile")]
    Profile,

    #[at("/profile/edit")]
    EditProfile,

    #[at("/posts/:id")]
    Post { id: String },

    #[at("/posts/create")]
    CreatePost,

    #[at("/posts/:id/edit")]
    EditPost { id: String },


    #[at("/auth/sign-in")]
    SignIn,

    #[at("/auth/sign-up")]
    SignUp,

    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(routes: Route) -> Html {
    match routes {
        Route::Home => html! {
            <RequireAuth>
                <Home />
            </RequireAuth>
        },
        Route::Search => html! {
            <RequireAuth>
                <Search />
            </RequireAuth>
        },
        Route::EditProfile => html! {
            <RequireAuth>
                <ProfileEdit />
            </RequireAuth>
        },
        Route::Profile => html! {
            <RequireAuth>
                <Profile />
            </RequireAuth>
        },
        Route::CreatePost => html! {
            <RequireAuth>
                <PostCreate />
            </RequireAuth>
        },
        Route::EditPost { id } => html! {
            <RequireAuth>
                <PostEdit {id} />
            </RequireAuth>
        },
        Route::Post { id } => html! {
            <RequireAuth>
                <Post {id} />
            </RequireAuth>
        },
        Route::About => html! { <About /> },
        Route::SignIn => html! {
            <GuestOnly>
                <SignIn />
            </GuestOnly>
        },
        Route::SignUp => html! {
            <GuestOnly>
                <SignUp />
            </GuestOnly>
        },
        Route::NotFound => html! {
            <RequireAuth>
                <NotFound />
            </RequireAuth>
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_page_routes() {
        assert!(matches!(Route::recognize("/"), Some(Route::Home)));
        assert!(matches!(Route::recognize("/about"), Some(Route::About)));
        assert!(matches!(Route::recognize("/search"), Some(Route::Search)));
        assert!(matches!(Route::recognize("/profile"), Some(Route::Profile)));
        assert!(matches!(
            Route::recognize("/auth/sign-in"),
            Some(Route::SignIn)
        ));
        assert!(matches!(
            Route::recognize("/auth/sign-up"),
            Some(Route::SignUp)
        ));
        assert!(matches!(
            Route::recognize("/profile/edit"),
            Some(Route::EditProfile)
        ));
        assert!(matches!(
            Route::recognize("/posts/create"),
            Some(Route::CreatePost)
        ));
        assert!(matches!(
            Route::recognize("/posts/abc/edit"),
            Some(Route::EditPost { id }) if id == "abc"
        ));
        assert!(matches!(
            Route::recognize("/posts/abc"),
            Some(Route::Post { id }) if id == "abc"
        ));
    }
}
