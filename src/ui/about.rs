//! Version details and what the app is, including the disclaimer.

use dioxus::prelude::*;
use dioxus_i18n::t;

use super::user_view::InfoCard;

/// Android `versionCode` for this release. It has to increase with every upload.
const BUILD_NUMBER: u32 = 8;

#[component]
pub fn AboutPage() -> Element {
    rsx! {
        InfoCard { text: t!("app-version", version : env!("CARGO_PKG_VERSION")) }
        InfoCard { text: t!("build-number", number : BUILD_NUMBER) }
        div { class: "card m-1 bg-primary p-5 text-primary-content shadow-lg gap-2",
            p { class: "text-lg", {t!("description")} }
            p { class: "text-lg font-bold", {t!("disclaimer")} }
        }
    }
}
