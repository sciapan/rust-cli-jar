use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Jar {
    pub spent_per_day: f32,
    pub total: f32,
    pub start_date: NaiveDate,
    pub last_record_date: Option<NaiveDate>,
}
