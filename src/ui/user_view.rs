//! A user's estimate: name, days left and date of death.

use std::time::Duration;

use chrono::Local;
use dioxus::prelude::*;
use dioxus_i18n::t;

use super::state::{AppState, Page};

/// The display only changes when the date does, so checking once a minute is plenty.
const REFRESH_INTERVAL: Duration = Duration::from_secs(60);

#[component]
pub fn UserView(id: String) -> Element {
    let mut state = use_context::<AppState>();
    let mut refresh = use_signal(|| 0_u32);
    use_future(move || async move {
        loop {
            tokio::time::sleep(REFRESH_INTERVAL).await;
            refresh += 1;
        }
    });
    refresh.read();

    let Some(user) = state.user(&id) else {
        return rsx! {};
    };
    let language = state.language();
    let now = Local::now();
    let days_left = t!("days-left", days: user.days_left(now));
    let time_of_death =
        t!("time-of-death", date: language.format_date(user.death_date(now).naive_local()));

    rsx! {
        InfoCard { text: user.name.clone() }
        InfoCard { text: days_left }
        InfoCard { text: time_of_death }
        button {
            class: "btn btn-neutral btn-block rounded-full",
            onclick: move |_| state.open(Page::EditUser(id.clone())),
            {t!("edit")}
        }
    }
}

/// A large text card, the app's main visual element.
#[component]
pub fn InfoCard(text: String) -> Element {
    rsx! {
        div { class: "card m-1 bg-primary p-5 text-4xl text-primary-content shadow-lg wrap-anywhere",
            "{text}"
        }
    }
}
