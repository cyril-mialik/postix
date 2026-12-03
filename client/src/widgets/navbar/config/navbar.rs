use crate::shared::{
    config::{
        link::{ABOUT, CREATE_POST, HOME, PROFILE, SEARCH, SIGN_IN, SIGN_UP},
        route::Route,
    },
    model::link::Link,
};

pub const AUTH_NAVIGATION: [Link<Route>; 5] = [HOME, SEARCH, PROFILE, CREATE_POST, ABOUT];
pub const UNAUTH_NAVIGATION: [Link<Route>; 1] = [ABOUT];
pub const UNANUTH_ACTION: [Link<Route>; 2] = [SIGN_IN, SIGN_UP];
