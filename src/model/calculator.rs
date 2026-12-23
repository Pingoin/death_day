//! Piecewise curve for remaining life expectancy.
//!
//! Two straight lines cover younger ages and a hyperbola covers the oldest, which
//! keeps the result above zero at any age. The inputs come from the fit in
//! [`crate::model::fit`], run against `source_data/st2024.csv`.

use chrono::{DateTime, Duration, NaiveDateTime, TimeZone};

/// A year of 365.25 days, in seconds.
pub const SECONDS_PER_YEAR: f64 = 60.0 * 60.0 * 24.0 * 365.25;

/// The points from the life table that define a [`Calculator`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inputs {
    pub expectancy_at_birth: f64,
    pub half_critical_age: f64,
    pub expectancy_at_half_critical_age: f64,
    pub critical_age: f64,
    pub last_age: f64,
    pub expectancy_at_critical_age: f64,
    pub expectancy_at_last_age: f64,
}

/// Fitted inputs for men. `cargo run --example fit_model` regenerates these values.
pub const MALE_INPUTS: Inputs = Inputs {
    expectancy_at_birth: 78.33,
    half_critical_age: 41.0,
    expectancy_at_half_critical_age: 38.42,
    critical_age: 82.0,
    last_age: 100.0,
    expectancy_at_critical_age: 6.9,
    expectancy_at_last_age: 1.75,
};

/// Fitted inputs for women. `cargo run --example fit_model` regenerates these values.
pub const FEMALE_INPUTS: Inputs = Inputs {
    expectancy_at_birth: 83.18,
    half_critical_age: 42.0,
    expectancy_at_half_critical_age: 41.94,
    critical_age: 83.0,
    last_age: 100.0,
    expectancy_at_critical_age: 7.58,
    expectancy_at_last_age: 1.97,
};

/// The curve derived from a set of [`Inputs`].
#[derive(Clone, Copy, Debug)]
pub struct Calculator {
    half_critical_age: f64,
    critical_age: f64,
    m1: f64,
    b1: f64,
    m2: f64,
    b2: f64,
    k: f64,
    z: f64,
}

impl Calculator {
    pub fn new(inputs: Inputs) -> Self {
        let (m1, b1) = line(
            0.0,
            inputs.half_critical_age,
            inputs.expectancy_at_birth,
            inputs.expectancy_at_half_critical_age,
        );
        let (m2, b2) = line(
            inputs.half_critical_age,
            inputs.critical_age,
            inputs.expectancy_at_half_critical_age,
            inputs.expectancy_at_critical_age,
        );
        let (k, z) = hyperbola(
            inputs.critical_age,
            inputs.last_age,
            inputs.expectancy_at_critical_age,
            inputs.expectancy_at_last_age,
        );
        Self {
            half_critical_age: inputs.half_critical_age,
            critical_age: inputs.critical_age,
            m1,
            b1,
            m2,
            b2,
            k,
            z,
        }
    }

    /// Remaining life expectancy, in years, at `age` years.
    pub fn remaining_years(&self, age: f64) -> f64 {
        if age <= self.half_critical_age {
            self.m1 * age + self.b1
        } else if age <= self.critical_age {
            self.m2 * age + self.b2
        } else {
            self.k / (age + self.z)
        }
    }

    /// Estimated date of death for someone born at `birth`, as seen from `now`.
    ///
    /// The estimate depends on the current age, so it moves as `now` advances. The
    /// sums use real points in time, so daylight saving time can't shift the result.
    pub fn death_date<Tz: TimeZone>(
        &self,
        birth: NaiveDateTime,
        now: DateTime<Tz>,
    ) -> DateTime<Tz> {
        let lived = match now.timezone().from_local_datetime(&birth).earliest() {
            Some(birth) => now.clone() - birth,
            // The time was skipped by a clock change, so use plain clock times.
            None => now.naive_local() - birth,
        };
        let age = lived.num_seconds() as f64 / SECONDS_PER_YEAR;
        let remaining = self.remaining_years(age) * SECONDS_PER_YEAR;
        now + Duration::seconds(remaining.round() as i64)
    }
}

fn line(x1: f64, x2: f64, y1: f64, y2: f64) -> (f64, f64) {
    let m = (y2 - y1) / (x2 - x1);
    (m, y1 - x1 * m)
}

fn hyperbola(x1: f64, x2: f64, y1: f64, y2: f64) -> (f64, f64) {
    let z = (y1 * x1 - y2 * x2) / (y2 - y1);
    ((x2 + z) * y2, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use chrono_tz::Europe::Berlin;

    /// Values produced by the original Dart model: age, male, female.
    const REFERENCE: &[(f64, f64, f64)] = &[
        (0.0, 78.3300, 83.1800),
        (1.0, 77.3566, 82.1981),
        (10.0, 68.5959, 73.3610),
        (20.0, 58.8617, 63.5419),
        (30.0, 49.1276, 53.7229),
        (41.0, 38.4200, 42.9219),
        (42.0, 37.6512, 41.9400),
        (50.0, 31.5010, 35.2356),
        (60.0, 23.8132, 26.8551),
        (70.0, 16.1254, 18.4746),
        (80.0, 8.4376, 10.0941),
        (82.0, 6.9000, 8.4180),
        (83.0, 5.9304, 7.5800),
        (90.0, 2.9897, 3.4889),
        (100.0, 1.7500, 1.9700),
        (110.0, 1.2371, 1.3725),
    ];

    #[test]
    fn matches_the_dart_model() {
        let male = Calculator::new(MALE_INPUTS);
        let female = Calculator::new(FEMALE_INPUTS);
        for &(age, expected_male, expected_female) in REFERENCE {
            assert!(
                (male.remaining_years(age) - expected_male).abs() < 5.1e-5,
                "male at {age}"
            );
            assert!(
                (female.remaining_years(age) - expected_female).abs() < 5.1e-5,
                "female at {age}"
            );
        }
    }

    #[test]
    fn stays_positive_at_extreme_ages() {
        let male = Calculator::new(MALE_INPUTS);
        assert!(male.remaining_years(1000.0) > 0.0);
    }

    #[test]
    fn matches_the_dart_death_date() {
        // The Dart model returned 2052-10-08 05:33:28 for these inputs, in a German
        // time zone. The result is in summer time and `now` is not.
        let birth = NaiveDate::from_ymd_opt(1969, 7, 20)
            .unwrap()
            .and_hms_opt(20, 18, 4)
            .unwrap();
        let now = Berlin.with_ymd_and_hms(2026, 12, 23, 13, 0, 38).unwrap();
        let death = Calculator::new(MALE_INPUTS).death_date(birth, now);
        let expected = Berlin.with_ymd_and_hms(2052, 10, 8, 5, 33, 28).unwrap();
        assert!((death - expected).num_seconds().abs() <= 1, "{death}");
    }
}
