//! Language selection. The strings themselves live in `locales/*.ftl`.

use chrono::NaiveDateTime;
use dioxus_i18n::prelude::I18nConfig;
use dioxus_i18n::unic_langid::{LanguageIdentifier, langid};

const ENGLISH_STRINGS: &str = include_str!("../locales/en-US.ftl");
const GERMAN_STRINGS: &str = include_str!("../locales/de-DE.ftl");

/// A supported language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    German,
}

impl Language {
    /// Picks German for any German locale, and English for everything else.
    pub fn from_locale(locale: Option<&str>) -> Self {
        match locale {
            Some(locale) if locale.to_lowercase().starts_with("de") => Self::German,
            _ => Self::English,
        }
    }

    /// The language of the current system.
    pub fn detect() -> Self {
        Self::from_locale(sys_locale::get_locale().as_deref())
    }

    fn identifier(self) -> LanguageIdentifier {
        match self {
            Self::English => langid!("en-US"),
            Self::German => langid!("de-DE"),
        }
    }

    /// Translation setup for this language, falling back to English.
    pub fn i18n_config(self) -> I18nConfig {
        I18nConfig::new(self.identifier())
            .with_locale((langid!("en-US"), ENGLISH_STRINGS))
            .with_locale((langid!("de-DE"), GERMAN_STRINGS))
            .with_fallback(langid!("en-US"))
    }

    /// Formats a date the way this language writes it, without a time.
    pub fn format_date(self, date: NaiveDateTime) -> String {
        match self {
            Self::English => date.format("%-m/%-d/%Y").to_string(),
            Self::German => date.format("%-d.%-m.%Y").to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::User;

    fn message_ids(ftl: &str) -> Vec<&str> {
        let mut ids: Vec<&str> = ftl
            .lines()
            .filter_map(|line| line.split_once(" = "))
            .map(|(id, _)| id)
            .collect();
        ids.sort_unstable();
        ids
    }

    #[test]
    fn both_languages_define_the_same_strings() {
        assert!(!message_ids(ENGLISH_STRINGS).is_empty());
        assert_eq!(message_ids(ENGLISH_STRINGS), message_ids(GERMAN_STRINGS));
    }

    #[test]
    fn picks_german_only_for_german_locales() {
        assert_eq!(Language::from_locale(Some("de-DE")), Language::German);
        assert_eq!(Language::from_locale(Some("de_AT.UTF-8")), Language::German);
        assert_eq!(Language::from_locale(Some("en-US")), Language::English);
        assert_eq!(Language::from_locale(Some("fr-FR")), Language::English);
        assert_eq!(Language::from_locale(None), Language::English);
    }

    #[test]
    fn formats_dates_like_the_flutter_app() {
        let date = User::default_birth_date();
        assert_eq!(Language::English.format_date(date), "7/20/1969");
        assert_eq!(Language::German.format_date(date), "20.7.1969");
    }
}
