use yew::prelude::*;

#[derive(PartialEq)]
pub enum Tag {
    Div,
    Header,
    Footer,
    Section,
    Menu,
    Article,
    Form,
}

#[derive(Properties, PartialEq)]
pub struct BlockProps {
    #[prop_or_default]
    pub children: Children,

    #[prop_or_default]
    pub classes: Classes,

    #[prop_or(Tag::Div)]
    pub tag: Tag,

    #[prop_or_default]
    pub onsubmit: Callback<SubmitEvent>,

    #[prop_or_default]
    pub role: Option<AttrValue>,

    #[prop_or_default]
    pub aria_label: Option<AttrValue>,

    #[prop_or_default]
    pub aria_labelledby: Option<AttrValue>,

    #[prop_or_default]
    pub aria_modal: Option<AttrValue>,
}

#[function_component(Block)]
pub fn block(props: &BlockProps) -> Html {
    match props.tag {
        Tag::Section => html! {
            <section
                class={classes!("block", props.classes.clone())}
                role={props.role.clone()}
                aria-label={props.aria_label.clone()}
                aria-labelledby={props.aria_labelledby.clone()}
                aria-modal={props.aria_modal.clone()}
            >
                { for props.children.iter() }
            </section>
        },
        Tag::Header => html! {
            <header
                class={classes!("block", props.classes.clone())}
                role={props.role.clone()}
                aria-label={props.aria_label.clone()}
                aria-labelledby={props.aria_labelledby.clone()}
                aria-modal={props.aria_modal.clone()}
            >
                { for props.children.iter() }
            </header>
        },
        Tag::Footer => html! {
            <footer
                class={classes!("block", props.classes.clone())}
                role={props.role.clone()}
                aria-label={props.aria_label.clone()}
                aria-labelledby={props.aria_labelledby.clone()}
                aria-modal={props.aria_modal.clone()}
            >
                { for props.children.iter() }
            </footer>
        },
        Tag::Div => html! {
            <div
                class={classes!("block", props.classes.clone())}
                role={props.role.clone()}
                aria-label={props.aria_label.clone()}
                aria-labelledby={props.aria_labelledby.clone()}
                aria-modal={props.aria_modal.clone()}
            >
                { for props.children.iter() }
            </div>
        },
        Tag::Menu => html! {
            <menu
                class={classes!("block", props.classes.clone())}
                role={props.role.clone()}
                aria-label={props.aria_label.clone()}
                aria-labelledby={props.aria_labelledby.clone()}
                aria-modal={props.aria_modal.clone()}
            >
                { for props.children.iter() }
            </menu>
        },
        Tag::Article => html! {
            <article
                class={classes!("block", props.classes.clone())}
                role={props.role.clone()}
                aria-label={props.aria_label.clone()}
                aria-labelledby={props.aria_labelledby.clone()}
                aria-modal={props.aria_modal.clone()}
            >
                { for props.children.iter() }
            </article>
        },
        Tag::Form => html! {
            <form
                class={classes!("block", props.classes.clone())}
                onsubmit={props.onsubmit.clone()}
                role={props.role.clone()}
                aria-label={props.aria_label.clone()}
                aria-labelledby={props.aria_labelledby.clone()}
                aria-modal={props.aria_modal.clone()}
            >
                { for props.children.iter() }
            </form>
        },
    }
}
