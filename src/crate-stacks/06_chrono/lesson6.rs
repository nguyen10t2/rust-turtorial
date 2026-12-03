//! Lesson 6 — format dài, `NaiveTime`, mili giây và so sánh thời điểm.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};

/// Bài 6.1: format ngày kiểu `Thursday, 03 December 2026`.
pub fn long_date(date: NaiveDate) -> String {
    todo!("dùng date.format(\"%A, %d %B %Y\").to_string()")
}

/// Bài 6.2: parse giờ dạng `HH:MM:SS`.
pub fn parse_time(input: &str) -> Result<NaiveTime, chrono::ParseError> {
    todo!("dùng NaiveTime::parse_from_str(input, \"%H:%M:%S\")")
}

/// Bài 6.3: tạo giờ kèm mili giây; giá trị không hợp lệ trả `None`.
pub fn time_with_millis(hour: u32, minute: u32, second: u32, milli: u32) -> Option<NaiveTime> {
    todo!("dùng NaiveTime::from_hms_milli_opt(hour, minute, second, milli)")
}

/// Bài 6.4: số giây kể từ nửa đêm.
pub fn seconds_since_midnight(time: NaiveTime) -> u32 {
    todo!("dùng time.num_seconds_from_midnight()")
}

/// Bài 6.5: tổng mili giây kể từ epoch, coi thời điểm là UTC.
pub fn epoch_millis(time: NaiveDateTime) -> i64 {
    todo!("dùng time.and_utc().timestamp_millis()")
}

/// Bài 6.6: tạo `NaiveDateTime` từ mili giây epoch, coi là UTC.
pub fn from_epoch_millis(millis: i64) -> Option<NaiveDateTime> {
    todo!("dùng chrono::DateTime::from_timestamp_millis(millis).map(|time| time.naive_utc())")
}

/// Bài 6.7: phần mili giây của thời điểm (0..=999).
pub fn millis_part(time: NaiveDateTime) -> u32 {
    todo!("dùng time.and_utc().timestamp_subsec_millis()")
}

/// Bài 6.8: trả thời điểm muộn hơn trong hai thời điểm.
pub fn later(left: NaiveDateTime, right: NaiveDateTime) -> NaiveDateTime {
    todo!("dùng left.max(right)")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn datetime(hour: u32, minute: u32, second: u32, milli: u32) -> NaiveDateTime {
        date(1970, 1, 1)
            .and_hms_milli_opt(hour, minute, second, milli)
            .unwrap()
    }

    #[test]
    fn formats_long_dates() {
        assert_eq!(long_date(date(2026, 12, 3)), "Thursday, 03 December 2026");
        assert_eq!(long_date(date(2026, 1, 1)), "Thursday, 01 January 2026");
    }

    #[test]
    fn parses_times_and_builds_with_millis() {
        let time = NaiveTime::from_hms_opt(10, 20, 30).unwrap();
        assert_eq!(parse_time("10:20:30").unwrap(), time);
        assert!(parse_time("10:20").is_err());
        assert!(parse_time("25:00:00").is_err());

        let with_millis = NaiveTime::from_hms_milli_opt(10, 20, 30, 250).unwrap();
        assert_eq!(time_with_millis(10, 20, 30, 250), Some(with_millis));
        assert_eq!(time_with_millis(10, 20, 30, 1000), None);
        assert_eq!(time_with_millis(24, 0, 0, 0), None);
    }

    #[test]
    fn counts_seconds_since_midnight() {
        let time = NaiveTime::from_hms_opt(10, 20, 30).unwrap();
        assert_eq!(seconds_since_midnight(time), 37_230);
        assert_eq!(
            seconds_since_midnight(NaiveTime::from_hms_opt(0, 0, 0).unwrap()),
            0
        );
    }

    #[test]
    fn converts_epoch_millis_both_ways() {
        let time = datetime(0, 0, 1, 0);
        assert_eq!(epoch_millis(time), 1_000);
        assert_eq!(from_epoch_millis(1_000), Some(time));
        assert_eq!(from_epoch_millis(0), Some(datetime(0, 0, 0, 0)));
        assert_eq!(from_epoch_millis(i64::MAX), None);
    }

    #[test]
    fn reads_millisecond_part() {
        assert_eq!(millis_part(datetime(10, 20, 30, 250)), 250);
        assert_eq!(millis_part(datetime(10, 20, 30, 0)), 0);
    }

    #[test]
    fn picks_the_later_datetime() {
        let early = datetime(1, 0, 0, 0);
        let late = datetime(2, 0, 0, 0);
        assert_eq!(later(early, late), late);
        assert_eq!(later(late, early), late);
        assert_eq!(later(early, early), early);
    }
}
