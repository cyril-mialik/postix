use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct SelectProps {
    pub id: String,
    pub label: String,
    pub value: String,
    pub options: Vec<SelectOption>,

    #[prop_or_default]
    pub disabled: bool,

    #[prop_or_default]
    pub on_change: Callback<String>,

    #[prop_or_default]
    pub classes: Classes,
}

fn selected_index(options: &[SelectOption], value: &str) -> usize {
    options
        .iter()
        .position(|option| option.value == value)
        .unwrap_or(0)
}

#[function_component(Select)]
pub fn select(props: &SelectProps) -> Html {
    let is_open = use_state(|| false);
    let active_index = use_state(|| selected_index(&props.options, &props.value));

    let selected_option = props
        .options
        .iter()
        .find(|option| option.value == props.value);
    let label_id = format!("{}-label", props.id);
    let listbox_id = format!("{}-listbox", props.id);
    let active_descendant = props
        .options
        .get(*active_index)
        .map(|_| format!("{listbox_id}-option-{}", *active_index));

    let on_toggle = {
        let is_open = is_open.clone();
        let active_index = active_index.clone();
        let options = props.options.clone();
        let value = props.value.clone();
        Callback::from(move |_| {
            if *is_open {
                is_open.set(false);
            } else {
                active_index.set(selected_index(&options, &value));
                is_open.set(true);
            }
        })
    };

    let on_keydown = {
        let is_open = is_open.clone();
        let active_index = active_index.clone();
        let options = props.options.clone();
        let value = props.value.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |event: KeyboardEvent| {
            let count = options.len();
            if count == 0 {
                return;
            }

            let current = (*active_index).min(count - 1);
            let selected = selected_index(&options, &value).min(count - 1);
            match event.key().as_str() {
                "ArrowDown" => {
                    event.prevent_default();
                    let next = if *is_open {
                        (current + 1) % count
                    } else {
                        selected
                    };
                    active_index.set(next);
                    is_open.set(true);
                }
                "ArrowUp" => {
                    event.prevent_default();
                    let next = if *is_open {
                        (current + count - 1) % count
                    } else {
                        selected
                    };
                    active_index.set(next);
                    is_open.set(true);
                }
                "Home" => {
                    event.prevent_default();
                    active_index.set(0);
                    is_open.set(true);
                }
                "End" => {
                    event.prevent_default();
                    active_index.set(count - 1);
                    is_open.set(true);
                }
                "Enter" | " " => {
                    event.prevent_default();
                    if *is_open {
                        if let Some(option) = options.get(current) {
                            on_change.emit(option.value.clone());
                        }
                        is_open.set(false);
                    } else {
                        active_index.set(selected);
                        is_open.set(true);
                    }
                }
                "Escape" => {
                    if *is_open {
                        event.prevent_default();
                        is_open.set(false);
                    }
                }
                key if key.chars().count() == 1 => {
                    if let Some(index) = options.iter().position(|option| {
                        option.label.to_lowercase().starts_with(&key.to_lowercase())
                    }) {
                        active_index.set(index);
                        on_change.emit(options[index].value.clone());
                        is_open.set(false);
                    }
                }
                _ => {}
            }
        })
    };

    let on_focusout = {
        let is_open = is_open.clone();
        Callback::from(move |_: FocusEvent| is_open.set(false))
    };

    html! {
        <div class={classes!("select", props.classes.clone())} onfocusout={on_focusout}>
            <label id={label_id.clone()} class="select__label" for={props.id.clone()}>
                {props.label.clone()}
            </label>
            <div class="select__control">
                <button
                    id={props.id.clone()}
                    class="select__trigger"
                    type="button"
                    role="combobox"
                    aria-labelledby={label_id.clone()}
                    aria-haspopup="listbox"
                    aria-expanded={if *is_open { "true" } else { "false" }}
                    aria-controls={listbox_id.clone()}
                    aria-activedescendant={if *is_open { active_descendant } else { None }}
                    disabled={props.disabled}
                    onclick={on_toggle}
                    onkeydown={on_keydown}
                >
                    <span class="select__value">
                        {selected_option.map(|option| option.label.as_str()).unwrap_or("")}
                    </span>
                    <span class="select__indicator" aria-hidden="true"></span>
                </button>
                <div
                    id={listbox_id.clone()}
                    class="select__listbox"
                    role="listbox"
                    aria-labelledby={label_id}
                    hidden={!*is_open}
                >
                    {for props.options.iter().enumerate().map(|(index, option)| {
                        let option_value = option.value.clone();
                        let on_change = props.on_change.clone();
                        let is_open = is_open.clone();
                        let active_index = active_index.clone();
                        let on_mousedown = Callback::from(|event: MouseEvent| event.prevent_default());
                        html! {
                            <div
                                id={format!("{listbox_id}-option-{index}")}
                                class={classes!(
                                    "select__option",
                                    if *active_index == index { "select__option--active" } else { "" }
                                )}
                                role="option"
                                aria-selected={if option.value == props.value { "true" } else { "false" }}
                                tabindex="-1"
                                onmouseenter={Callback::from(move |_| active_index.set(index))}
                                onmousedown={on_mousedown}
                                onclick={Callback::from(move |_| {
                                    on_change.emit(option_value.clone());
                                    is_open.set(false);
                                })}
                            >
                                {option.label.clone()}
                            </div>
                        }
                    })}
                </div>
            </div>
        </div>
    }
}
