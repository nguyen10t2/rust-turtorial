//! Lesson 2 — `DateTime<Utc>`, RFC 3339 và UNIX timestamp.

use chrono::{DateTime, Datelike, NaiveDate, Utc, Weekday};

/// Bài 2.1: parse chuỗi RFC 3339 (ví dụ `2026-12-03T10:20:30Z`) về UTC.
pub fn parse_rfc3339(input: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
    todo!("dùng DateTime::parse_from_rfc3339(input)? rồi .with_timezone(&Utc) và bọc Ok")
}

/// Bài 2.2: đổi thời điểm UTC thành số giây UNIX.
pub fn to_unix(time: DateTime<Utc>) -> i64 {
    todo!("dùng time.timestamp()")
}

/// Bài 2.3: tạo thời điểm UTC từ số giây UNIX; trả `None` nếu ngoài phạm vi.
pub fn from_unix(seconds: i64) -> Option<DateTime<Utc>> {
    todo!("dùng DateTime::from_timestamp(seconds, 0)")
}

/// Bài 2.4: kiểm tra ngày rơi vào thứ Bảy hoặc Chủ Nhật.
pub fn is_weekend(date: NaiveDate) -> bool {
    todo!("dùng matches!(date.weekday(), Weekday::Sat | Weekday::Sun)")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn parses_rfc3339_to_utc() {
        let time = parse_rfc3339("1970-01-01T00:00:00Z").unwrap();
        assert_eq!(to_unix(time), 0);

        let time = parse_rfc3339("2026-12-03T10:20:30Z").unwrap();
        assert_eq!(to_unix(time), 1_796_293_230);
        assert!(parse_rfc3339("2026-12-03").is_err());
    }

    #[test]
    fn converts_unix_timestamps_both_ways() {
        let time = from_unix(1_700_000_000).unwrap();
        assert_eq!(to_unix(time), 1_700_000_000);
        assert_eq!(to_unix(from_unix(0).unwrap()), 0);
        assert_eq!(from_unix(i64::MAX), None);
    }

    #[test]
    fn detects_weekends() {
        assert!(!is_weekend(date(2026, 12, 3)));
        assert!(is_weekend(date(2026, 12, 5)));
        assert!(is_weekend(date(2026, 12, 6)));
    }
}
