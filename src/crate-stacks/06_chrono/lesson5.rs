//! Lesson 5 — `Months`, `Days`, tuần ISO và thứ tự ngày trong năm.

use chrono::{Datelike, Days, Months, NaiveDate, Weekday};

/// Bài 5.1: cộng số tháng; ngày không tồn tại ở tháng mới sẽ lấy ngày cuối tháng.
pub fn add_months(date: NaiveDate, months: u32) -> Option<NaiveDate> {
    todo!("dùng date.checked_add_months(Months::new(months))")
}

/// Bài 5.2: trừ số ngày; trả `None` nếu vượt phạm vi.
pub fn sub_days(date: NaiveDate, days: u64) -> Option<NaiveDate> {
    todo!("dùng date.checked_sub_days(Days::new(days))")
}

/// Bài 5.3: ngày của thứ `weekday` lần thứ `n` trong tháng (`n` bắt đầu từ 1).
pub fn nth_weekday(year: i32, month: u32, weekday: Weekday, n: u8) -> Option<NaiveDate> {
    todo!("dùng NaiveDate::from_weekday_of_month_opt(year, month, weekday, n)")
}

/// Bài 5.4: trả `(năm ISO, tuần ISO)` của ngày.
pub fn iso_week(date: NaiveDate) -> (i32, u32) {
    todo!("dùng date.iso_week(), rồi .year() và .week()")
}

/// Bài 5.5: số thứ tự ngày trong năm (1..=366).
pub fn day_of_year(date: NaiveDate) -> u32 {
    todo!("dùng date.ordinal()")
}

/// Bài 5.6: tạo lại ngày từ năm và số thứ tự trong năm.
pub fn from_day_of_year(year: i32, ordinal: u32) -> Option<NaiveDate> {
    todo!("dùng NaiveDate::from_yo_opt(year, ordinal)")
}

/// Bài 5.7: quý của ngày (1..=4).
pub fn quarter(date: NaiveDate) -> u32 {
    todo!("dùng (date.month() - 1) / 3 + 1")
}

/// Bài 5.8: số ngày từ `start` tới `end`, âm nếu `end` trước `start`.
pub fn days_until(start: NaiveDate, end: NaiveDate) -> i64 {
    todo!("dùng end.signed_duration_since(start).num_days()")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn adds_months_clamping_to_month_end() {
        assert_eq!(add_months(date(2026, 1, 31), 1), Some(date(2026, 2, 28)));
        assert_eq!(add_months(date(2026, 11, 15), 2), Some(date(2027, 1, 15)));
        assert_eq!(add_months(date(2026, 1, 1), 0), Some(date(2026, 1, 1)));
    }

    #[test]
    fn subtracts_days() {
        assert_eq!(sub_days(date(2026, 3, 1), 1), Some(date(2026, 2, 28)));
        assert_eq!(sub_days(date(2026, 1, 1), 0), Some(date(2026, 1, 1)));
    }

    #[test]
    fn finds_nth_weekday_of_month() {
        assert_eq!(
            nth_weekday(2026, 12, Weekday::Thu, 1),
            Some(date(2026, 12, 3))
        );
        assert_eq!(
            nth_weekday(2026, 12, Weekday::Thu, 2),
            Some(date(2026, 12, 10))
        );
        assert_eq!(nth_weekday(2026, 12, Weekday::Thu, 0), None);
        assert_eq!(nth_weekday(2026, 12, Weekday::Thu, 6), None);
    }

    #[test]
    fn reports_iso_week_and_ordinal() {
        assert_eq!(iso_week(date(2026, 12, 3)), (2026, 49));
        assert_eq!(day_of_year(date(2026, 12, 3)), 337);
        assert_eq!(day_of_year(date(2026, 1, 1)), 1);
    }

    #[test]
    fn rebuilds_date_from_ordinal() {
        assert_eq!(from_day_of_year(2026, 337), Some(date(2026, 12, 3)));
        assert_eq!(from_day_of_year(2026, 1), Some(date(2026, 1, 1)));
        assert_eq!(from_day_of_year(2026, 0), None);
        assert_eq!(from_day_of_year(2026, 366), None);
    }

    #[test]
    fn reports_quarter_and_span() {
        assert_eq!(quarter(date(2026, 3, 31)), 1);
        assert_eq!(quarter(date(2026, 4, 1)), 2);
        assert_eq!(quarter(date(2026, 12, 31)), 4);

        assert_eq!(days_until(date(2026, 12, 1), date(2026, 12, 3)), 2);
        assert_eq!(days_until(date(2026, 12, 3), date(2026, 12, 1)), -2);
        assert_eq!(days_until(date(2026, 12, 3), date(2026, 12, 3)), 0);
    }
}
