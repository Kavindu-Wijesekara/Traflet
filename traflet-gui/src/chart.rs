//! The numbers behind the two charts.

use crate::data::Day;
use chrono::{Days, NaiveDate};

/// Totals for the `count` calendar days ending at `today` (`YYYY-MM-DD`),
/// oldest first, with zero for days that have no record.
pub fn last_days(days: &[Day], today: &str, count: u64) -> Vec<Day> {
    let Ok(today) = NaiveDate::parse_from_str(today, "%Y-%m-%d") else {
        return Vec::new();
    };
    (0..count)
        .rev()
        .filter_map(|back| today.checked_sub_days(Days::new(back)))
        .map(|date| {
            let day = date.format("%Y-%m-%d").to_string();
            let total = days.iter().find(|d| d.day == day).map_or(0, |d| d.total);
            Day { day, total }
        })
        .collect()
}

/// A round number at or above `peak`, for the top of the speed axis.
pub fn axis_top(peak: f64) -> f64 {
    let mut step = 10_000.0;
    loop {
        for times in [1.0, 2.0, 5.0] {
            if step * times >= peak {
                return step * times;
            }
        }
        step *= 10.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(day: &str, total: u64) -> Day {
        Day { day: day.into(), total }
    }

    #[test]
    fn missing_days_are_zero_and_older_days_are_left_out() {
        let days = [day("2027-01-01", 5), day("2026-12-30", 3), day("2026-12-01", 9)];
        assert_eq!(last_days(&days, "2027-01-01", 3), [day("2026-12-30", 3), day("2026-12-31", 0), day("2027-01-01", 5)]);
    }

    #[test]
    fn axis_tops_are_round_and_never_tiny() {
        assert_eq!(axis_top(0.0), 10_000.0);
        assert_eq!(axis_top(10_001.0), 20_000.0);
        assert_eq!(axis_top(2_600_000.0), 5_000_000.0);
        assert_eq!(axis_top(5_000_001.0), 10_000_000.0);
    }
}
