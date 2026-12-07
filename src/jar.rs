use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Jar {
    pub spent_per_day: Decimal,
    pub total: Decimal,
    pub start_date: NaiveDate,
    pub last_record_date: Option<NaiveDate>,
}
