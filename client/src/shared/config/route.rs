use std::borrow::Cow;

use yew_router::Routable;

use crate::shared::model::route::RouteMeta;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Index,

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
    #[at("/not-found")]
    NotFound,
}

pub const INDEX: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/"),
    name: "Index",
    route: Route::Index,
};

pub const ABOUT: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/about"),
    name: "About",
    route: Route::About,
};

pub const HOME: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/home"),
    name: "Home",
    route: Route::Home,
};

pub const SEARCH: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/search"),
    name: "Search",
    route: Route::Search,
};

pub const PROFILE: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/profile"),
    name: "Profile",
    route: Route::Profile,
};

pub const EDIT_PROFILE: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/profile/edit"),
    name: "Edit Profile",
    route: Route::EditProfile,
};

pub const CREATE_POST: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/posts/create"),
    name: "Create Post",
    route: Route::CreatePost,
};

pub const SIGN_IN: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/auth/sign-in"),
    name: "Sign In",
    route: Route::SignIn,
};

pub const SIGN_UP: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/auth/sign-up"),
    name: "Sign Up",
    route: Route::SignUp,
};

pub const NOT_FOUND: RouteMeta<Route> = RouteMeta {
    path: Cow::Borrowed("/not-found"),
    name: "Not Found",
    route: Route::NotFound,
};

pub fn post(id: impl Into<String>) -> RouteMeta<Route> {
    let id = id.into();
    let path = Cow::Owned(format!("/posts/{id}"));

    RouteMeta {
        path,
        name: "Post",
        route: Route::Post { id },
    }
}

pub fn edit_post(id: impl Into<String>) -> RouteMeta<Route> {
    let id = id.into();
    let path = Cow::Owned(format!("/posts/{id}/edit"));

    RouteMeta {
        path,
        name: "Edit Post",
        route: Route::EditPost { id },
    }
}
