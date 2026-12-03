//! Lesson 1 — `Duration` và `Instant`.
//!
//! `Duration` là khoảng thời gian; `Instant` là mốc đơn điệu dùng để đo thời gian
//! trôi qua. Không dùng `SystemTime` để đo vì đồng hồ hệ thống có thể bị chỉnh.

use std::time::{Duration, Instant};

/// Bài 1.1: định dạng khoảng thời gian thành `"Xh Ym Zs"`.
///
/// Bỏ phần lẻ dưới giây; ví dụ 3661 giây → `"1h 1m 1s"`.
pub fn format_duration(duration: Duration) -> String {
    todo!(
        "lấy total giây; tính hours = total / 3600, minutes = ..., seconds = ...; ghép chuỗi dạng Xh Ym Zs"
    )
}

/// Bài 1.2: cộng hai khoảng thời gian.
pub fn add(a: Duration, b: Duration) -> Duration {
    todo!("dùng phép cộng Duration (a + b)")
}

/// Bài 1.3: đo thời gian chạy một closure.
pub fn measure<F: FnOnce()>(task: F) -> Duration {
    todo!("lấy start = Instant::now(); gọi task(); trả start.elapsed()")
}

/// Bài 1.4: trả khoảng thời gian ngắn hơn; bằng nhau thì trả `a`.
pub fn shorter(a: Duration, b: Duration) -> Duration {
    todo!("so sánh a <= b rồi trả a, ngược lại trả b")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hours_minutes_seconds() {
        assert_eq!(format_duration(Duration::from_secs(0)), "0h 0m 0s");
        assert_eq!(format_duration(Duration::from_secs(59)), "0h 0m 59s");
        assert_eq!(format_duration(Duration::from_secs(3661)), "1h 1m 1s");
        assert_eq!(format_duration(Duration::from_secs(90_061)), "25h 1m 1s");
    }

    #[test]
    fn adds_and_compares_durations() {
        let one = Duration::from_millis(1);
        let two = Duration::from_millis(2);
        assert_eq!(add(one, two), Duration::from_millis(3));
        assert_eq!(shorter(two, one), one);
        assert_eq!(shorter(one, one), one);
    }

    #[test]
    fn measures_a_task() {
        let elapsed = measure(|| {
            let mut sum = 0;
            for n in 0..100 {
                sum += n;
            }
            assert_eq!(sum, 4950);
        });
        assert!(elapsed <= Duration::from_secs(5));
    }
}
