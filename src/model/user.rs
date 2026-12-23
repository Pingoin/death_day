//! A person tracked in the app.

use chrono::{DateTime, NaiveDate, NaiveDateTime, TimeZone};
use uuid::Uuid;

use super::{Calculator, FEMALE_INPUTS, MALE_INPUTS};

/// Selects which fitted curve applies. Stored as an integer in the database.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gender {
    #[default]
    Male = 0,
    Female = 1,
}

impl Gender {
    pub const ALL: [Gender; 2] = [Gender::Male, Gender::Female];

    /// Converts a stored value. Returns `None` for anything unrecognized.
    pub fn from_i64(value: i64) -> Option<Self> {
        match value {
            0 => Some(Self::Male),
            1 => Some(Self::Female),
            _ => None,
        }
    }
}

/// A person and the details the estimate depends on.
#[derive(Clone, Debug, PartialEq)]
pub struct User {
    pub id: String,
    pub name: String,
    pub gender: Gender,
    pub birth_date: NaiveDateTime,
}

impl User {
    /// A new person with a fresh ID.
    pub fn new(name: String, gender: Gender, birth_date: NaiveDateTime) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            gender,
            birth_date,
        }
    }

    /// The date of birth offered on a new form: the Moon landing.
    pub fn default_birth_date() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(1969, 7, 20)
            .and_then(|date| date.and_hms_opt(20, 18, 4))
            .expect("valid constant date")
    }

    /// Estimated date of death, as seen from `now`.
    pub fn death_date<Tz: TimeZone>(&self, now: DateTime<Tz>) -> DateTime<Tz> {
        let inputs = match self.gender {
            Gender::Male => MALE_INPUTS,
            Gender::Female => FEMALE_INPUTS,
        };
        Calculator::new(inputs).death_date(self.birth_date, now)
    }

    /// Whole days until the estimated date of death, as seen from `now`.
    pub fn days_left<Tz: TimeZone>(&self, now: DateTime<Tz>) -> i64 {
        (self.death_date(now.clone()) - now).num_days()
    }
}
