pub mod jar;

use crate::jar::Jar;
use chrono::Utc;
use inquire::Confirm;
use inquire::CustomType;
use std::fs::File;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config_path = "config.json";
    let mut jar;

    if !Path::new(config_path).exists() {
        let spent_per_day_input =
            CustomType::<f32>::new("How much do you spend per day?").prompt()?;
        let current_date = Utc::now().date_naive();

        jar = Jar {
            spent_per_day: spent_per_day_input,
            total: 0.0,
            start_date: current_date,
        };

        let file = File::create(config_path)?;
        serde_json::to_writer_pretty(file, &jar)?;
    } else {
        let file = File::open(config_path)?;
        jar = serde_json::from_reader(file)?;
    }

    let added_to_jar = Confirm::new("Did you save today? (y/N)")
        .with_default(false)
        .prompt()?;

    if added_to_jar {
        jar.total += jar.spent_per_day;
    } else {
        jar.total -= jar.spent_per_day;
    }

    let file = File::create(config_path)?;
    serde_json::to_writer_pretty(file, &jar)?;

    Ok(())
}
