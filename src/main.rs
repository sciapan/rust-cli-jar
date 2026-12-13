pub mod jar;

use crate::jar::Jar;
use chrono::{Days, NaiveDate, Utc};
use inquire::Confirm;
use inquire::CustomType;
use rust_decimal::Decimal;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config_path = "config.json";
    let current_date = Utc::now().date_naive();

    let is_config_mode = std::env::args().nth(1).as_deref() == Some("config");
    let is_config_exists = Path::new(config_path).exists();

    configure(config_path, current_date, is_config_exists, is_config_mode)?;

    let mut jar: Jar = read_config_file(config_path)?;

    let mut session_total = Decimal::ZERO;

    // first boot - ask once
    if jar.last_record_date.is_none() {
        session_total += add_to_jar(&mut jar, None)?;
    } else {
        let last_record_date = jar.last_record_date.unwrap();
        let num_days = (current_date - last_record_date).num_days();

        // ask to add to jar for every missing day
        for day in 1..=num_days {
            let for_date = last_record_date
                .checked_add_days(Days::new(day as u64))
                .unwrap();
            if for_date == current_date {
                session_total += add_to_jar(&mut jar, None)?;
            } else {
                session_total += add_to_jar(&mut jar, Some(for_date))?;
            }
        }
    }

    jar.last_record_date = Some(current_date);
    write_config_file(config_path, &jar)?;

    if session_total != Decimal::ZERO {
        show_animation(session_total > Decimal::ZERO, jar.total)?;
    }

    Ok(())
}

fn add_to_jar(
    jar: &mut Jar,
    for_date: Option<NaiveDate>,
) -> Result<Decimal, Box<dyn std::error::Error>> {
    let date_part = match for_date {
        None => String::from("today"),
        Some(date) => date.to_string(),
    };

    let message = format!("Did you save {}?", date_part);
    let added_to_jar = Confirm::new(&message).with_default(false).prompt()?;

    let delta = if added_to_jar {
        jar.spent_per_day
    } else {
        -jar.spent_per_day
    };

    jar.total += delta;

    Ok(delta)
}

fn show_animation(is_added: bool, total: Decimal) -> io::Result<()> {
    use std::io::IsTerminal;
    const WIDTH: usize = 45;
    const HEIGHT: usize = 21;
    const BALANCE_WIDTH: usize = 37;
    const DEPOSIT: &str = include_str!("../assets/jar-animation/deposit.txt");
    const WITHDRAWAL: &str = include_str!("../assets/jar-animation/withdrawal.txt");
    const BALANCE: &str = include_str!("../assets/jar-animation/balance.txt");

    let amount = format!("Total {total}");
    let final_frame = BALANCE.replace("{BALANCE}", &format!("{amount:^BALANCE_WIDTH$}"));
    let frames = if is_added { DEPOSIT } else { WITHDRAWAL };
    let mut out = io::stdout().lock();

    if !out.is_terminal() {
        return writeln!(out, "{}", final_frame.trim_matches('\n'));
    }

    let frames = frames.strip_suffix('\n').unwrap_or(frames);
    let final_frame = final_frame.strip_suffix('\n').unwrap_or(&final_frame);
    for (index, frame) in frames
        .split("\n---FRAME---\n")
        .chain(std::iter::once(final_frame))
        .enumerate()
    {
        if index > 0 {
            write!(out, "\x1b[{HEIGHT}A\r")?;
        }

        for row in frame.split('\n') {
            writeln!(out, "{row:<WIDTH$}")?;
        }

        out.flush()?;
        if frame != final_frame {
            std::thread::sleep(Duration::from_millis(65));
        }
    }

    Ok(())
}

fn configure(
    config_path: &str,
    current_date: NaiveDate,
    is_config_exists: bool,
    is_config_mode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut jar;
    let spent_per_day_input;

    // show prompt for configuration, only if we're in configure mode
    if !is_config_exists || is_config_mode {
        spent_per_day_input =
            CustomType::<Decimal>::new("How much do you spend per day?").prompt()?;

        if !is_config_exists {
            jar = Jar {
                spent_per_day: spent_per_day_input,
                total: Decimal::ZERO,
                start_date: current_date,
                last_record_date: None,
            };
        } else {
            jar = read_config_file(config_path)?;
            jar.spent_per_day = spent_per_day_input;
        }

        write_config_file(config_path, &jar)?;
    }

    Ok(())
}

fn write_config_file(config_path: &str, jar: &Jar) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(config_path)?;
    serde_json::to_writer_pretty(file, &jar)?;

    Ok(())
}

fn read_config_file(config_path: &str) -> Result<Jar, Box<dyn std::error::Error>> {
    let file = File::open(config_path)?;
    let jar = serde_json::from_reader(file)?;

    Ok(jar)
}
