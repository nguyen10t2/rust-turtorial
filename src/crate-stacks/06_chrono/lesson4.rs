//! Lesson 4 — timezone cố định, RFC 3339 và ngày trong tuần.

use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, TimeZone, Utc, Weekday};

/// Bài 4.1: đổi thời điểm UTC sang múi giờ Việt Nam (UTC+7).
pub fn to_vietnam(time: DateTime<Utc>) -> DateTime<FixedOffset> {
    todo!("tạo FixedOffset::east_opt(7 * 3600).unwrap() rồi time.with_timezone(&offset)")
}

/// Bài 4.2: trả offset so với UTC theo giây, ví dụ +7h → 25200.
pub fn offset_seconds(time: DateTime<FixedOffset>) -> i32 {
    todo!("dùng time.offset().local_minus_utc()")
}

/// Bài 4.3: format thời điểm theo RFC 3339.
pub fn rfc3339(time: DateTime<FixedOffset>) -> String {
    todo!("dùng time.to_rfc3339()")
}

/// Bài 4.4: tạo thời điểm theo múi giờ offset giờ cho trước rồi đổi về UTC.
pub fn utc_from_offset(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    offset_hours: i32,
) -> Option<DateTime<Utc>> {
    todo!(
        "tạo FixedOffset::east_opt(offset_hours * 3600)?, dùng with_ymd_and_hms(...).single() rồi with_timezone(&Utc)"
    )
}

/// Bài 4.5: trả tên ngày trong tuần tiếng Anh viết tắt (`Mon`, `Tue`, ...).
pub fn weekday_short(date: NaiveDate) -> &'static str {
    todo!("match date.weekday() với các biến thể Weekday để trả Mon/Tue/Wed/Thu/Fri/Sat/Sun")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    fn utc() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 3, 10, 20, 30).unwrap()
    }

    #[test]
    fn converts_utc_to_vietnam_time() {
        let vn = to_vietnam(utc());
        assert_eq!(vn.hour(), 17);
        assert_eq!(vn.minute(), 20);
        assert_eq!(offset_seconds(vn), 7 * 3600);
    }

    #[test]
    fn formats_rfc3339() {
        let vn = to_vietnam(utc());
        assert_eq!(rfc3339(vn), "2026-12-03T17:20:30+07:00");
    }

    #[test]
    fn builds_utc_from_local_offset() {
        let result = utc_from_offset(2026, 12, 3, 10, 7).unwrap();
        assert_eq!(result.hour(), 3);
        assert_eq!(result.day(), 3);
        assert!(utc_from_offset(2026, 12, 3, 10, 99).is_none());
    }

    #[test]
    fn names_weekdays() {
        assert_eq!(
            weekday_short(NaiveDate::from_ymd_opt(2026, 12, 3).unwrap()),
            "Thu"
        );
        assert_eq!(
            weekday_short(NaiveDate::from_ymd_opt(2026, 12, 5).unwrap()),
            "Sat"
        );
        assert_eq!(
            weekday_short(NaiveDate::from_ymd_opt(2026, 12, 6).unwrap()),
            "Sun"
        );
        assert_eq!(Weekday::Mon.num_days_from_monday(), 0);
    }
}
