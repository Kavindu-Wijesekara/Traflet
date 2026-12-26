//! Human-readable sizes and dates.

use chrono::NaiveDate;

pub fn bytes(n: u64) -> String {
    let f = n as f64;
    // The cut-offs are where rounding would otherwise print "1000".
    if n < 1_000 {
        format!("{n} B")
    } else if f < 999_500.0 {
        format!("{:.0} KB", f / 1e3)
    } else if f < 9_950_000.0 {
        format!("{:.1} MB", f / 1e6)
    } else if f < 999_500_000.0 {
        format!("{:.0} MB", f / 1e6)
    } else {
        format!("{:.1} GB", f / 1e9)
    }
}

/// `today` and `day` are `YYYY-MM-DD`.
pub fn day_label(day: &str, today: &str) -> String {
    let Ok(date) = NaiveDate::parse_from_str(day, "%Y-%m-%d") else {
        return day.to_string();
    };
    let same_year = day.get(..4) == today.get(..4);
    let pattern = if same_year { "%a %-d %b" } else { "%a %-d %b %Y" };
    date.format(pattern).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_use_decimal_units() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(999), "999 B");
        assert_eq!(bytes(1_500), "2 KB");
        assert_eq!(bytes(2_500_000), "2.5 MB");
        assert_eq!(bytes(90_000_000), "90 MB");
        assert_eq!(bytes(3_400_000_000), "3.4 GB");
    }

    #[test]
    fn rounding_never_prints_a_thousand_of_a_unit() {
        assert_eq!(bytes(999_999), "1.0 MB");
        assert_eq!(bytes(9_949_999), "9.9 MB");
        assert_eq!(bytes(9_950_000), "10 MB");
        assert_eq!(bytes(999_999_999), "1.0 GB");
    }

    #[test]
    fn dates_show_the_year_only_when_it_differs() {
        assert_eq!(day_label("2026-12-26", "2026-12-26"), "Sat 26 Dec");
        assert_eq!(day_label("2026-12-31", "2027-01-02"), "Thu 31 Dec 2026");
        assert_eq!(day_label("garbage", "2026-12-26"), "garbage");
    }
}
