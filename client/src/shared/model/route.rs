use std::borrow::Cow;
use yew_router::Routable;

#[derive(Clone, PartialEq)]
pub struct RouteMeta<T: Routable> {
    pub path: Cow<'static, str>,
    pub name: &'static str,
    pub route: T,
}
