use yew::prelude::*;

use crate::shared::ui::{
    block::Block, content::Content, footer::Footer, header::Header, wrapper::Wrapper,
};

#[derive(Properties, PartialEq)]
pub struct PageProps {
    #[prop_or_default]
    pub classes: Classes,

    #[prop_or_default]
    pub children: Children,

    #[prop_or(None)]
    pub header: Option<Html>,

    #[prop_or(None)]
    pub footer: Option<Html>,
}

#[function_component(Page)]
pub fn page(props: &PageProps) -> Html {
    html! {
        <Wrapper classes={classes!("page", props.classes.clone())}>
            if let Some(header) = &props.header {
                <Block classes="page__header">
                    <Header classes="page__header-container">
                        { header.clone() }
                    </Header>
                </Block>
            }

            <div class="page__content">
                <Content classes="page__content-container">
                    { props.children.clone() }
                </Content>
            </div>

            if let Some(footer) = &props.footer {
                <Block classes="page__footer">
                    <Footer classes="page__footer-container">
                        { footer.clone() }
                    </Footer>
                </Block>
            }
        </Wrapper>
    }
}
