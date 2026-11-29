pub mod jar;

use crate::jar::Jar;
use chrono::{Days, NaiveDate, Utc};
use inquire::Confirm;
use inquire::CustomType;
use std::fs::File;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config_path = "config.json";

    let current_date = Utc::now().date_naive();
    let mut jar;

    if !Path::new(config_path).exists() {
        let spent_per_day_input =
            CustomType::<f32>::new("How much do you spend per day?").prompt()?;

        jar = Jar {
            spent_per_day: spent_per_day_input,
            total: 0.0,
            start_date: current_date,
            last_record_date: None,
        };

        let file = File::create(config_path)?;
        serde_json::to_writer_pretty(file, &jar)?;
    } else {
        let file = File::open(config_path)?;
        jar = serde_json::from_reader(file)?;
    }

    // first boot - ask once
    if jar.last_record_date.is_none() {
        add_to_jar(&mut jar, None)?;
    } else {
        let last_record_date = jar.last_record_date.unwrap();
        let num_days = (current_date - last_record_date).num_days();

        // ask to add to jar for every missing day
        for day in 1..=num_days {
            let for_date = last_record_date
                .checked_add_days(Days::new(day as u64))
                .unwrap();
            if for_date == current_date {
                add_to_jar(&mut jar, None)?;
            } else {
                add_to_jar(&mut jar, Some(for_date))?;
            }
        }
    }

    jar.last_record_date = Some(current_date);
    let file = File::create(config_path)?;
    serde_json::to_writer_pretty(file, &jar)?;

    Ok(())
}

pub fn add_to_jar(
    jar: &mut Jar,
    for_date: Option<NaiveDate>,
) -> Result<(), Box<dyn std::error::Error>> {
    let date_part = match for_date {
        None => String::from("today"),
        Some(date) => date.to_string(),
    };

    let message = format!("Did you save {}?", date_part);
    let added_to_jar = Confirm::new(&message).with_default(false).prompt()?;

    if added_to_jar {
        jar.total += jar.spent_per_day;
    } else {
        jar.total -= jar.spent_per_day;
    }

    Ok(())
}
