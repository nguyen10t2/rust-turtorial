//! Lesson 2 — `SystemTime` và mốc UNIX epoch.

use std::time::{Duration, SystemTime, SystemTimeError, UNIX_EPOCH};

/// Bài 2.1: tạo `SystemTime` từ số giây kể từ UNIX epoch.
pub fn from_unix_seconds(seconds: u64) -> SystemTime {
    todo!("dùng UNIX_EPOCH + Duration::from_secs(seconds)")
}

/// Bài 2.2: đổi `SystemTime` thành số giây kể từ epoch.
///
/// Thời điểm trước epoch trả lỗi `SystemTimeError`.
pub fn unix_seconds(time: SystemTime) -> Result<u64, SystemTimeError> {
    todo!("dùng time.duration_since(UNIX_EPOCH).map(|duration| duration.as_secs())")
}

/// Bài 2.3: cộng thêm số giây vào một thời điểm.
pub fn plus_seconds(time: SystemTime, seconds: u64) -> SystemTime {
    todo!("dùng time + Duration::from_secs(seconds)")
}

/// Bài 2.4: kiểm tra `time` có nằm sau `UNIX_EPOCH` hay không.
pub fn is_after_epoch(time: SystemTime) -> bool {
    todo!("dùng time > UNIX_EPOCH")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_unix_seconds_both_ways() {
        let epoch = from_unix_seconds(0);
        assert_eq!(epoch, UNIX_EPOCH);
        assert_eq!(unix_seconds(epoch).unwrap(), 0);

        let time = from_unix_seconds(1_700_000_000);
        assert_eq!(unix_seconds(time).unwrap(), 1_700_000_000);
    }

    #[test]
    fn adds_seconds_to_a_time() {
        let time = from_unix_seconds(100);
        assert_eq!(plus_seconds(time, 50), from_unix_seconds(150));
    }

    #[test]
    fn rejects_times_before_epoch() {
        let before = UNIX_EPOCH - Duration::from_secs(1);
        assert!(unix_seconds(before).is_err());
        assert!(!is_after_epoch(before));
        assert!(is_after_epoch(from_unix_seconds(1)));
    }
}
