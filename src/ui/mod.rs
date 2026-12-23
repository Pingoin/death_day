//! The user interface: a sidebar and the current page.

mod about;
mod form;
mod icons;
mod sidebar;
mod state;
mod user_view;

use dioxus::prelude::*;
use dioxus_i18n::prelude::use_init_i18n;
use dioxus_i18n::t;

use crate::db::{self, Database};
use crate::model::User;
use about::AboutPage;
use form::UserForm;
use sidebar::Sidebar;
pub use state::{AppState, Page};
use user_view::UserView;

static CSS: Asset = asset!("/assets/tailwind.css");

/// The root component. Opens the database, then shows the app.
#[component]
pub fn App() -> Element {
    let mut state = use_context_provider(AppState::new);
    use_init_i18n(|| state.language().i18n_config());

    use_future(move || async move {
        match Database::open(&db::default_path()).await {
            Ok(database) => state.start(database).await,
            Err(error) => state.report(error),
        }
    });

    rsx! {
        // `viewport-fit=cover` makes the status and navigation bar sizes available to CSS.
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no, viewport-fit=cover",
        }
        document::Stylesheet { href: CSS }
        div {
            "data-theme": "deathday",
            class: "flex h-full bg-base-200 text-base-content",
            Sidebar {}
            main { class: "flex-1 min-w-0 overflow-y-auto",
                if let Some(detail) = state.error() {
                    div { role: "alert", class: "alert alert-error m-1",
                        {t!("storage-error", detail : detail)}
                    }
                }
                if state.is_ready() {
                    CurrentPage {}
                }
            }
        }
    }
}

#[component]
fn CurrentPage() -> Element {
    let state = use_context::<AppState>();
    let page = state.page();
    match page {
        Page::NewUser => rsx! {
            FreshForm { user: None }
        },
        Page::EditUser(id) => match state.user(&id) {
            Some(user) => rsx! {
                FreshForm { user: Some(user) }
            },
            None => rsx! {},
        },
        Page::User(id) => rsx! {
            UserView { id }
        },
        Page::About => rsx! {
            AboutPage {}
        },
    }
}

/// A [`UserForm`] that starts over whenever it is given a different user.
///
/// One user's details must never carry over into another user's form or a new one.
/// Dioxus only treats a changed `key` as a new component inside a list, and reuses
/// the existing state everywhere else, so this is a list of one on purpose.
#[component]
fn FreshForm(user: Option<User>) -> Element {
    rsx! {
        for user in [user] {
            UserForm {
                key: "{user.as_ref().map_or(\"new\", |user| user.id.as_str())}",
                user,
            }
        }
    }
}
