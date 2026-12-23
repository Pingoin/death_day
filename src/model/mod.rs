//! The life expectancy model, independent of storage and UI.

mod calculator;
pub mod fit;
mod user;

pub use calculator::{Calculator, FEMALE_INPUTS, Inputs, MALE_INPUTS, SECONDS_PER_YEAR};
pub use user::{Gender, User};
