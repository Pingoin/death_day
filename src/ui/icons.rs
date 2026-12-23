//! Sidebar icons, matching the Material icons the Flutter app used.

use dioxus::prelude::*;

static COFFEE: Asset = asset!("/assets/bmc-logo-no-background.png");

#[derive(Clone, Copy, PartialEq)]
pub enum IconKind {
    Person,
    AddCircle,
    Home,
    Coffee,
}

#[component]
pub fn Icon(kind: IconKind) -> Element {
    let path = match kind {
        IconKind::Person => {
            "M12 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z"
        }
        IconKind::AddCircle => {
            "M13 7h-2v4H7v2h4v4h2v-4h4v-2h-4V7zm-1-5C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm0 18c-4.41 0-8-3.59-8-8s3.59-8 8-8 8 3.59 8 8-3.59 8-8 8z"
        }
        IconKind::Home => "M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z",
        // The logo is tinted with the text color, as Flutter's ImageIcon did.
        IconKind::Coffee => {
            return rsx! {
                span {
                    class: "block h-6 w-6 bg-current",
                    style: "mask: url({COFFEE}) center / contain no-repeat; -webkit-mask: url({COFFEE}) center / contain no-repeat;",
                }
            };
        }
    };
    rsx! {
        svg {
            class: "h-6 w-6 fill-current",
            view_box: "0 0 24 24",
            "aria-hidden": "true",
            path { d: "{path}" }
        }
    }
}
