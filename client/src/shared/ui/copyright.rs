use chrono::Datelike;
use yew::prelude::*;

#[function_component(Copyright)]
pub fn copyright() -> Html {
    let name = "postix".to_uppercase();
    let description = "Was made for educational purposes only";
    let copyright_symbol = '©';
    let date = chrono::Utc::now().year();

    html! {
        <div class="copyright">
            <p class="copyright__text">
                { format!("{copyright_symbol} {date} {name}. {description}.") }
            </p>
        </div>
    }
}
