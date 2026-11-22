use crate::{
    app::Route,
    features::main_menu::{
        config::link::{ABOUT, CREATE, HOME, PROFILE, SEARCH, SIGN_IN, SIGN_UP},
        model::menu_link::MenuLink,
    },
};

pub const AUTH_MAIN_MENU: [MenuLink<Route>; 5] = [HOME, SEARCH, PROFILE, CREATE, ABOUT];
pub const UNAUTH_MAIN_MENU: [MenuLink<Route>; 1] = [ABOUT];
pub const UNANUTH_ACTION_MENU: [MenuLink<Route>; 2] = [SIGN_IN, SIGN_UP];
