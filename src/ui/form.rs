//! The form for creating or editing a user.

use chrono::{Duration, Local, NaiveDate, NaiveDateTime};
use dioxus::prelude::*;
use dioxus_i18n::t;

use super::state::AppState;
use crate::model::{Gender, User};

const INPUT_DATE_FORMAT: &str = "%Y-%m-%d";
const OLDEST_AGE_DAYS: i64 = 365 * 130;

/// Creates a user when `user` is `None`, and edits `user` otherwise.
#[component]
pub fn UserForm(user: Option<User>) -> Element {
    let mut state = use_context::<AppState>();

    let is_new = user.is_none();
    let existing_id = user.as_ref().map(|user| user.id.clone());

    let mut name = use_signal({
        let name = user
            .as_ref()
            .map(|user| user.name.clone())
            .unwrap_or_default();
        move || name
    });
    let mut gender = use_signal({
        let gender = user.as_ref().map(|user| user.gender).unwrap_or_default();
        move || gender
    });
    let mut birth_date = use_signal({
        let date = user
            .as_ref()
            .map_or_else(User::default_birth_date, |user| user.birth_date);
        move || date
    });
    let mut name_missing = use_signal(|| false);
    let mut confirming_delete = use_signal(|| false);
    let mut busy = use_signal(|| false);

    let today = Local::now().date_naive();
    let earliest = today - Duration::days(OLDEST_AGE_DAYS);

    let save = {
        let existing_id = existing_id.clone();
        move |event: FormEvent| {
            event.prevent_default();
            let trimmed = name.read().trim().to_owned();
            if trimmed.is_empty() {
                name_missing.set(true);
                return;
            }
            if busy() {
                return;
            }
            busy.set(true);
            let gender = gender();
            let birth_date = birth_date();
            let existing_id = existing_id.clone();
            spawn(async move {
                match existing_id {
                    Some(id) => {
                        state
                            .update_user(User {
                                id,
                                name: trimmed,
                                gender,
                                birth_date,
                            })
                            .await
                    }
                    None => state.add_user(User::new(trimmed, gender, birth_date)).await,
                }
                busy.set(false);
            });
        }
    };

    rsx! {
        form {
            class: "flex min-h-full flex-col justify-center gap-2 p-2",
            onsubmit: save,
            label { class: "floating-label [&>span]:bg-transparent",
                span { {t!("name-label")} }
                input {
                    class: "input input-ghost w-full rounded-none border-0 border-b border-base-content focus:outline-none",
                    class: if name_missing() { "border-error" },
                    r#type: "text",
                    placeholder: t!("name-label"),
                    aria_invalid: name_missing(),
                    // Set once: rewriting the value on each render can lose keystrokes.
                    initial_value: "{name}",
                    oninput: move |event| {
                        name.set(event.value());
                        name_missing.set(false);
                    },
                }
            }
            if name_missing() {
                p { role: "alert", class: "text-sm text-error", {t!("name-required")} }
            }
            label { class: "btn btn-neutral self-center rounded-full font-medium",
                span { {t!("birth-date")} }
                input {
                    class: "cursor-pointer bg-transparent outline-none",
                    r#type: "date",
                    min: "{earliest.format(INPUT_DATE_FORMAT)}",
                    max: "{today.format(INPUT_DATE_FORMAT)}",
                    initial_value: "{birth_date().format(INPUT_DATE_FORMAT)}",
                    onchange: move |event| {
                        // A cleared or out-of-range field keeps the last valid date.
                        if let Some(date) = parse_birth_date(&event.value(), earliest, today) {
                            birth_date.set(date);
                        }
                    },
                }
            }
            select {
                class: "select select-ghost w-fit self-center rounded-none border-0 border-b border-base-content/50 font-bold focus:outline-none",
                aria_label: t!("gender-label"),
                onchange: move |event| {
                    gender
                        .set(if event.value() == "female" { Gender::Female } else { Gender::Male });
                },
                option { value: "male", selected: gender() == Gender::Male, {t!("male")} }
                option { value: "female", selected: gender() == Gender::Female, {t!("female")} }
            }
            div { class: "flex flex-wrap gap-1",
                if !is_new {
                    button {
                        class: "btn btn-neutral rounded-full",
                        r#type: "button",
                        onclick: move |_| confirming_delete.set(true),
                        {t!("delete")}
                    }
                }
                button {
                    class: "btn btn-neutral rounded-full",
                    r#type: "submit",
                    disabled: busy(),
                    if is_new {
                        {t!("add-user")}
                    } else {
                        {t!("update-user")}
                    }
                }
            }
        }
        if confirming_delete() {
            if let Some(id) = existing_id {
                dialog { class: "modal modal-open", open: true,
                    div { class: "modal-box",
                        p { {t!("confirm-delete")} }
                        div { class: "modal-action",
                            button {
                                class: "btn btn-ghost rounded-full",
                                onclick: move |_| confirming_delete.set(false),
                                {t!("cancel")}
                            }
                            button {
                                class: "btn btn-error rounded-full",
                                disabled: busy(),
                                onclick: move |_| {
                                    busy.set(true);
                                    let id = id.clone();
                                    spawn(async move {
                                        state.delete_user(id).await;
                                        busy.set(false);
                                    });
                                },
                                {t!("delete")}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Reads a date input's value, rejecting anything outside the allowed range.
///
/// Picked dates are stored at local midnight.
fn parse_birth_date(value: &str, earliest: NaiveDate, latest: NaiveDate) -> Option<NaiveDateTime> {
    NaiveDate::parse_from_str(value, INPUT_DATE_FORMAT)
        .ok()
        .filter(|date| (earliest..=latest).contains(date))
        .and_then(|date| date.and_hms_opt(0, 0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn accepts_dates_in_range_at_midnight() {
        let parsed = parse_birth_date("2000-02-29", date(1900, 1, 1), date(2026, 1, 1)).unwrap();
        assert_eq!(parsed, date(2000, 2, 29).and_hms_opt(0, 0, 0).unwrap());
    }

    #[test]
    fn rejects_empty_and_out_of_range_dates() {
        let (earliest, latest) = (date(1900, 1, 1), date(2026, 1, 1));
        assert_eq!(parse_birth_date("", earliest, latest), None);
        assert_eq!(parse_birth_date("1899-12-31", earliest, latest), None);
        assert_eq!(parse_birth_date("2026-01-02", earliest, latest), None);
    }
}
