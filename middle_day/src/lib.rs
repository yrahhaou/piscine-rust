use chrono::prelude::*;

pub fn middle_day(year: u32) -> Option<chrono::Weekday> {
    let the_year = NaiveDate::from_ymd_opt(year.try_into().unwrap(), 2, 29);
    if the_year.is_some() {
        return None;
    }
    let dt = NaiveDate::from_yo_opt(year.try_into().unwrap(), 183);
    Some(dt.expect("REASON").weekday())
}
