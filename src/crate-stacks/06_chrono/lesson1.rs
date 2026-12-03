//! Lesson 1 — `NaiveDate`, parse/format và khoảng cách ngày.

use chrono::{Duration, NaiveDate};

/// Bài 1.1: parse ngày dạng `YYYY-MM-DD`.
pub fn parse_date(input: &str) -> Result<NaiveDate, chrono::ParseError> {
    todo!("dùng NaiveDate::parse_from_str(input, \"%Y-%m-%d\")")
}

/// Bài 1.2: format ngày theo kiểu Việt Nam `DD/MM/YYYY`.
pub fn format_date(date: NaiveDate) -> String {
    todo!("dùng date.format(\"%d/%m/%Y\").to_string()")
}

/// Bài 1.3: số ngày từ `start` đến `end` (âm nếu `end` trước `start`).
pub fn days_between(start: NaiveDate, end: NaiveDate) -> i64 {
    todo!("dùng (end - start).num_days()")
}

/// Bài 1.4: cộng thêm số ngày; trả `None` nếu vượt phạm vi biểu diễn.
pub fn add_days(date: NaiveDate, days: i64) -> Option<NaiveDate> {
    todo!("dùng date.checked_add_signed(Duration::days(days))")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn parses_and_formats_dates() {
        assert_eq!(parse_date("2026-12-03").unwrap(), date(2026, 12, 3));
        assert!(parse_date("03/12/2026").is_err());
        assert_eq!(format_date(date(2026, 12, 3)), "03/12/2026");
    }

    #[test]
    fn computes_day_differences() {
        assert_eq!(days_between(date(2026, 12, 1), date(2026, 12, 3)), 2);
        assert_eq!(days_between(date(2026, 12, 3), date(2026, 12, 1)), -2);
        assert_eq!(days_between(date(2026, 12, 3), date(2026, 12, 3)), 0);
    }

    #[test]
    fn adds_days_across_month_boundary() {
        assert_eq!(add_days(date(2026, 11, 30), 1), Some(date(2026, 12, 1)));
        assert_eq!(add_days(date(2026, 1, 1), -1), Some(date(2025, 12, 31)));
        assert_eq!(add_days(date(2026, 12, 3), 0), Some(date(2026, 12, 3)));
    }
}
