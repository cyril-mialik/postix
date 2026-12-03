use crate::shared::config::route::{
    ABOUT as ABOUT_ROUTE, CREATE_POST as CREATE_POST_ROUTE, HOME as HOME_ROUTE,
    PROFILE as PROFILE_ROUTE, Route, SEARCH as SEARCH_ROUTE, SIGN_IN as SIGN_IN_ROUTE,
    SIGN_UP as SIGN_UP_ROUTE,
};
use crate::shared::model::link::Link;

pub const HOME: Link<Route> = Link {
    id: 1,
    name: HOME_ROUTE.name,
    to: HOME_ROUTE.route,
};

pub const PROFILE: Link<Route> = Link {
    id: 2,
    name: PROFILE_ROUTE.name,
    to: PROFILE_ROUTE.route,
};

pub const SEARCH: Link<Route> = Link {
    id: 3,
    name: SEARCH_ROUTE.name,
    to: SEARCH_ROUTE.route,
};

pub const CREATE_POST: Link<Route> = Link {
    id: 4,
    name: CREATE_POST_ROUTE.name,
    to: CREATE_POST_ROUTE.route,
};

pub const ABOUT: Link<Route> = Link {
    id: 5,
    name: ABOUT_ROUTE.name,
    to: ABOUT_ROUTE.route,
};

pub const SIGN_IN: Link<Route> = Link {
    id: 6,
    name: SIGN_IN_ROUTE.name,
    to: SIGN_IN_ROUTE.route,
};

pub const SIGN_UP: Link<Route> = Link {
    id: 7,
    name: SIGN_UP_ROUTE.name,
    to: SIGN_UP_ROUTE.route,
};
