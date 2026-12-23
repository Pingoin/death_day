//! Refits the model to `source_data/st2024.csv` and prints the inputs.
//! Copy any changes into `MALE_INPUTS` and `FEMALE_INPUTS` in `src/model/calculator.rs`.

use death_day::model::fit::{fit, parse_life_table};

fn main() -> Result<(), String> {
    let table = parse_life_table(include_str!("../source_data/st2024.csv"))?;
    println!("male:   {:#?}", fit(&table.male));
    println!("female: {:#?}", fit(&table.female));
    Ok(())
}
