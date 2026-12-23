//! The navigation sidebar: users, then the fixed entries.
//!
//! The selected entry is derived from the current page rather than stored, so it
//! can't drift when users are added or removed.

use dioxus::prelude::*;
use dioxus_i18n::t;

use super::icons::{Icon, IconKind};
use super::state::{AppState, Page};

const COFFEE_URL: &str = "https://www.buymeacoffee.com/pingoin";

#[component]
pub fn Sidebar() -> Element {
    let mut state = use_context::<AppState>();
    let page = state.page();

    rsx! {
        nav { class: "w-20 min-[600px]:w-64 shrink-0 h-full overflow-y-auto bg-base-100 py-2",
            for user in state.users() {
                Entry {
                    key: "{user.id}",
                    icon: IconKind::Person,
                    label: user.name.clone(),
                    selected: page.is_for_user(&user.id),
                    onclick: {
                        let id = user.id.clone();
                        move |_| state.open(Page::User(id.clone()))
                    },
                }
            }
            Entry {
                icon: IconKind::AddCircle,
                label: t!("new-user"),
                selected: page == Page::NewUser,
                onclick: move |_| state.open(Page::NewUser),
            }
            Entry {
                icon: IconKind::Home,
                label: t!("about"),
                selected: page == Page::About,
                onclick: move |_| state.open(Page::About),
            }
            Entry {
                icon: IconKind::Coffee,
                label: t!("buy-me-a-coffee"),
                selected: false,
                onclick: move |_| {
                    if let Err(error) = webbrowser::open(COFFEE_URL) {
                        state.report(error);
                    }
                    state.open(Page::About);
                },
            }
        }
    }
}

#[component]
fn Entry(
    icon: IconKind,
    label: String,
    selected: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let pill = if selected { "bg-base-300" } else { "" };
    let text = if selected {
        "text-base-content"
    } else {
        "text-accent"
    };
    rsx! {
        button {
            class: "flex w-full items-center gap-3 px-3 py-1.5 cursor-pointer text-left",
            aria_label: "{label}",
            aria_current: if selected { "page" },
            onclick: move |event| onclick.call(event),
            span { class: "flex h-8 w-14 shrink-0 items-center justify-center rounded-full {pill}",
                Icon { kind: icon }
            }
            span { class: "hidden min-[600px]:block truncate text-xs font-bold {text}",
                "{label}"
            }
        }
    }
}
