use yew::prelude::*;

use crate::{
    features::search::{SearchFilters, SearchFiltersState},
    shared::ui::{container::Container, intro::Intro, page::Page},
    widgets::{foobar::ui::foobar::Foobar, navbar::ui::navbar::Navbar, post_feed::PostFeed},
};

#[function_component(Search)]
pub fn search() -> Html {
    let filters = use_state(SearchFiltersState::default);
    let on_search = {
        let filters = filters.clone();
        Callback::from(move |value: SearchFiltersState| filters.set(value))
    };

    html! {
        <Page
            classes="page"
            header={html! { <Navbar classes="page__navbar" /> }}
            footer={html! { <Foobar classes="page__foobar" /> }}
        >
            <Container classes="page__search">
                <Intro
                    classes="page__intro"
                    subtitle="Discover"
                    title="Find a story"
                    description="Search stories by title, text, tag, or author."
                />

                <SearchFilters on_search={on_search} />

                <PostFeed
                    query={filters.query.clone()}
                    search_field={filters.search_field}
                    period={filters.period.clone()}
                    sort={filters.sort.clone()}
                />
            </Container>
        </Page>
    }
}
