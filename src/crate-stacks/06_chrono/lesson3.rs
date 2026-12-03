//! Lesson 3 — `NaiveDateTime`, `Duration` và phép toán thời gian.

use chrono::{Duration, NaiveDate, NaiveDateTime};

/// Bài 3.1: parse `YYYY-MM-DD HH:MM:SS` thành `NaiveDateTime`.
pub fn parse_datetime(input: &str) -> Result<NaiveDateTime, chrono::ParseError> {
    todo!("dùng NaiveDateTime::parse_from_str(input, \"%Y-%m-%d %H:%M:%S\")")
}

/// Bài 3.2: ghép ngày và giờ/phút/giây; giờ không hợp lệ trả `None`.
pub fn at_time(date: NaiveDate, hour: u32, minute: u32, second: u32) -> Option<NaiveDateTime> {
    todo!("dùng date.and_hms_opt(hour, minute, second)")
}

/// Bài 3.3: số giây từ `start` đến `end`, có thể âm.
pub fn seconds_between(start: NaiveDateTime, end: NaiveDateTime) -> i64 {
    todo!("dùng (end - start).num_seconds()")
}

/// Bài 3.4: cộng thêm số phút; trả `None` nếu vượt phạm vi.
pub fn add_minutes(time: NaiveDateTime, minutes: i64) -> Option<NaiveDateTime> {
    todo!("dùng time.checked_add_signed(Duration::minutes(minutes))")
}

/// Bài 3.5: format giờ:phút theo `HH:MM`.
pub fn hour_minute(time: NaiveDateTime) -> String {
    todo!("dùng time.format(\"%H:%M\").to_string()")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 3).unwrap()
    }

    fn datetime() -> NaiveDateTime {
        date().and_hms_opt(10, 20, 30).unwrap()
    }

    #[test]
    fn parses_and_builds_datetimes() {
        assert_eq!(parse_datetime("2026-12-03 10:20:30").unwrap(), datetime());
        assert!(parse_datetime("2026-12-03").is_err());
        assert_eq!(at_time(date(), 10, 20, 30), Some(datetime()));
        assert_eq!(at_time(date(), 25, 0, 0), None);
    }

    #[test]
    fn computes_seconds_between() {
        let start = date().and_hms_opt(10, 0, 0).unwrap();
        let end = date().and_hms_opt(10, 1, 30).unwrap();
        assert_eq!(seconds_between(start, end), 90);
        assert_eq!(seconds_between(end, start), -90);
        assert_eq!(seconds_between(start, start), 0);
    }

    #[test]
    fn adds_minutes_across_hours() {
        assert_eq!(
            add_minutes(datetime(), 50),
            Some(date().and_hms_opt(11, 10, 30).unwrap())
        );
        assert_eq!(add_minutes(datetime(), 0), Some(datetime()));
    }

    #[test]
    fn formats_hour_and_minute() {
        assert_eq!(hour_minute(datetime()), "10:20");
        assert_eq!(hour_minute(date().and_hms_opt(9, 5, 0).unwrap()), "09:05");
    }
}
