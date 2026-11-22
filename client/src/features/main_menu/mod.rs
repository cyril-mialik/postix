mod config;
mod lib;
mod model;
mod ui;

pub use config::link::{ABOUT, CREATE, HOME, PROFILE, SEARCH, SIGN_IN, SIGN_UP};
pub use config::menu::{AUTH_MAIN_MENU, UNANUTH_ACTION_MENU, UNAUTH_MAIN_MENU};
pub use lib::link::render_link;
pub use model::menu_link::MenuLink;
pub use ui::main_menu::MainMenu;
