use chrono::{DateTime, NaiveDate, TimeDelta, Utc};

const JAKARTA_OFFSET_HOURS: i64 = 7;

#[must_use]
pub fn business_date(instant: DateTime<Utc>) -> NaiveDate {
    (instant + TimeDelta::hours(JAKARTA_OFFSET_HOURS)).date_naive()
}

#[must_use]
pub fn plan_date(instant: DateTime<Utc>) -> NaiveDate {
    let today = business_date(instant);
    today.succ_opt().unwrap_or(today)
}
