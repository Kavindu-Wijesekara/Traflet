//! Calendar days and billing periods.

use chrono::{Datelike, Months, NaiveDate};

/// A century. Anything longer is a mistake, not a range to fill with zeros.
const MAX_DAYS: i64 = 36_600;

pub fn day(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .ok()
        .filter(|d| (1970..=9999).contains(&d.year()))
        .ok_or_else(|| format!("not a date (YYYY-MM-DD): {text}"))
}

pub fn text(day: NaiveDate) -> String {
    day.format("%Y-%m-%d").to_string()
}

/// Every day from `from` to `to`, both included, oldest first.
pub fn range(from: &str, to: &str) -> Result<Vec<String>, String> {
    let (from, to) = (day(from)?, day(to)?);
    let length = (to - from).num_days() + 1;
    if !(1..=MAX_DAYS).contains(&length) {
        return Err(format!("not a usable date range: {from} to {to}"));
    }
    Ok(from.iter_days().take(length as usize).map(text).collect())
}

/// First and last day of the billing period holding `today`. In a month shorter
/// than `reset_day` the period starts on its last day.
pub fn period(today: NaiveDate, reset_day: u8) -> Result<(NaiveDate, NaiveDate), String> {
    let out_of_range = || format!("no billing period for {today}");
    // The start day within the month `months` away from today's.
    let start_in = |months: i32| {
        let first = today.with_day(1)?;
        let step = Months::new(months.unsigned_abs());
        let first = if months < 0 { first.checked_sub_months(step)? } else { first.checked_add_months(step)? };
        let last = first.checked_add_months(Months::new(1))?.pred_opt()?;
        first.with_day(u32::from(reset_day).min(last.day()))
    };
    let this_month = start_in(0).ok_or_else(out_of_range)?;
    let (start, next) = if this_month <= today {
        (this_month, start_in(1))
    } else {
        (start_in(-1).ok_or_else(out_of_range)?, Some(this_month))
    };
    let end = next.and_then(|n| n.pred_opt()).ok_or_else(out_of_range)?;
    Ok((start, end))
}
