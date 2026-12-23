//! Fits the curve in [`super::Calculator`] to a life table.
//!
//! Tries every critical age and keeps the one with the lowest sum of squared
//! relative errors. Run it with `cargo run --example fit_model`.

use super::{Calculator, Inputs};

/// Remaining life expectancy by age, read from a life table in CSV form.
#[derive(Debug, PartialEq)]
pub struct LifeTable {
    pub male: Vec<f64>,
    pub female: Vec<f64>,
}

const MALE_EXPECTANCY_COLUMN: usize = 8;
const FEMALE_EXPECTANCY_COLUMN: usize = 15;

/// Parses the CSV layout of `source_data/st2024.csv`: no header, one row per age.
pub fn parse_life_table(csv: &str) -> Result<LifeTable, String> {
    let mut table = LifeTable {
        male: Vec::new(),
        female: Vec::new(),
    };
    for (index, row) in csv
        .lines()
        .filter(|line| !line.trim().is_empty())
        .enumerate()
    {
        let cells: Vec<&str> = row.split(',').map(str::trim).collect();
        let read = |column: usize| -> Result<f64, String> {
            cells
                .get(column)
                .ok_or_else(|| format!("row {index}: missing column {column}"))?
                .parse()
                .map_err(|error| format!("row {index}, column {column}: {error}"))
        };
        table.male.push(read(MALE_EXPECTANCY_COLUMN)?);
        table.female.push(read(FEMALE_EXPECTANCY_COLUMN)?);
    }
    Ok(table)
}

/// Finds the inputs that best fit `expectancy`, which is indexed by age.
///
/// The search scores each candidate with a last age of `len + 1`, but returns
/// `len - 1`, the actual last age in the table. The original Dart fit did the same,
/// and this is what produced the shipped constants, so it is kept on purpose.
/// Making the two agree is a change to the model and has to be decided deliberately.
pub fn fit(expectancy: &[f64]) -> Inputs {
    let scoring_last_age = (expectancy.len() + 1) as f64;
    let actual_last_age = (expectancy.len() - 1) as f64;
    let last = expectancy[expectancy.len() - 1];

    let mut best: Option<(f64, Inputs)> = None;
    for critical in 1..expectancy.len() {
        // Rounds halves up, as Dart's `round` does for positive numbers.
        let half = (critical as f64 / 2.0).round() as usize;
        let mut inputs = Inputs {
            expectancy_at_birth: expectancy[0],
            half_critical_age: half as f64,
            expectancy_at_half_critical_age: expectancy[half],
            critical_age: critical as f64,
            last_age: scoring_last_age,
            expectancy_at_critical_age: expectancy[critical],
            expectancy_at_last_age: last,
        };
        let curve = Calculator::new(inputs);
        let error: f64 = expectancy
            .iter()
            .enumerate()
            .map(|(age, &actual)| ((actual - curve.remaining_years(age as f64)) / actual).powi(2))
            .sum();
        if best.as_ref().is_none_or(|(lowest, _)| error <= *lowest) {
            inputs.last_age = actual_last_age;
            best = Some((error, inputs));
        }
    }
    best.expect("life table has at least two rows").1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FEMALE_INPUTS, MALE_INPUTS};

    #[test]
    fn reproduces_the_shipped_constants() {
        let table = parse_life_table(include_str!("../../source_data/st2024.csv")).unwrap();
        assert_eq!(table.male.len(), 101);
        assert_eq!(fit(&table.male), MALE_INPUTS);
        assert_eq!(fit(&table.female), FEMALE_INPUTS);
    }

    #[test]
    fn reports_a_malformed_row() {
        assert!(parse_life_table("2020/22, 0, 1").is_err());
    }
}
