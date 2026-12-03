use yew::prelude::*;

use crate::{
    entities::post::SearchField,
    shared::ui::{
        block::Block,
        input::{Input, InputType},
        select::{Select, SelectOption},
    },
};

#[derive(Clone, PartialEq)]
pub struct SearchFiltersState {
    pub query: String,
    pub search_field: SearchField,
    pub period: String,
    pub sort: String,
}

impl Default for SearchFiltersState {
    fn default() -> Self {
        Self {
            query: String::new(),
            search_field: SearchField::All,
            period: "all".to_owned(),
            sort: "newest".to_owned(),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SearchFiltersProps {
    pub on_search: Callback<SearchFiltersState>,
}

#[function_component(SearchFilters)]
pub fn search_filters(props: &SearchFiltersProps) -> Html {
    let query = use_state(String::new);
    let field = use_state(|| "all".to_owned());
    let period = use_state(|| "all".to_owned());
    let sort = use_state(|| "newest".to_owned());

    let field_options = vec![
        SelectOption::new("all", "Title, content, and tags"),
        SelectOption::new("title", "Title"),
        SelectOption::new("content", "Content"),
    ];
    let period_options = vec![
        SelectOption::new("all", "Any time"),
        SelectOption::new("day", "Past day"),
        SelectOption::new("week", "Past week"),
        SelectOption::new("month", "Past month"),
    ];
    let sort_options = vec![
        SelectOption::new("newest", "Newest"),
        SelectOption::new("popular", "Popular"),
    ];

    let on_query = {
        let query = query.clone();
        Callback::from(move |value: String| query.set(value))
    };
    let on_field = {
        let field = field.clone();
        Callback::from(move |value: String| field.set(value))
    };
    let on_period = {
        let period = period.clone();
        Callback::from(move |value: String| period.set(value))
    };
    let on_sort = {
        let sort = sort.clone();
        Callback::from(move |value: String| sort.set(value))
    };
    let on_submit = {
        let query = query.clone();
        let field = field.clone();
        let period = period.clone();
        let sort = sort.clone();
        let on_search = props.on_search.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            let search_field = match field.as_str() {
                "title" => SearchField::Title,
                "content" => SearchField::Content,
                _ => SearchField::All,
            };
            on_search.emit(SearchFiltersState {
                query: (*query).clone(),
                search_field,
                period: (*period).clone(),
                sort: (*sort).clone(),
            });
        })
    };

    html! {
        <Block classes="search__form">
            <Input
                id="story-search"
                name="q"
                label="Search"
                input_type={InputType::Text}
                value={(*query).clone()}
                placeholder="Try “Rust”, “#writing”, or “@author”"
                on_change={on_query}
                classes="search__input"
            />
            <div class="search__filters">
                <Select
                    id="search-field"
                    label="In"
                    value={(*field).clone()}
                    options={field_options}
                    on_change={on_field}
                />
                <Select
                    id="search-period"
                    label="When"
                    value={(*period).clone()}
                    options={period_options}
                    on_change={on_period}
                />
                <Select
                    id="search-sort"
                    label="Sort"
                    value={(*sort).clone()}
                    options={sort_options}
                    on_change={on_sort}
                />
            </div>
            <button class="search__submit" type="submit">{"Find"}</button>
        </Block>
    }
}
