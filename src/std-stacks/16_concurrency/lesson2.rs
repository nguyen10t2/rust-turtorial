//! Lesson 2 — truyền dữ liệu qua channel (`mpsc`).
//!
//! Channel gồm sender và receiver. `send` chuyển dữ liệu qua kênh; `recv`
//! chờ nhận dữ liệu. Khi mọi sender bị drop, iterator phía nhận kết thúc —
//! đây là cách phổ biến để báo hiệu "hết dữ liệu".

use std::sync::mpsc;
use std::thread;

/// Bài 2.1: gửi từng số trong `values` qua channel rồi nhận lại theo đúng thứ tự.
pub fn round_trip(values: &[i32]) -> Vec<i32> {
    todo!("Tạo channel, gửi từng giá trị (clone sender nếu cần), drop sender rồi thu recv")
}

/// Bài 2.2: nhiều luồng cùng gửi, mỗi luồng nhân đôi giá trị trước khi gửi.
///
/// Clone sender cho mỗi luồng; khi tất cả sender bị drop, phía nhận dừng.
pub fn fan_in(values: &[i32]) -> Vec<i32> {
    todo!("Với mỗi value spawn luồng gửi value*2 qua sender đã clone; drop tx rồi thu hết")
}

/// Bài 2.3: đọc cho tới khi kênh đóng bằng vòng lặp `for` trên receiver.
///
/// `for received in rx` tự dừng khi mọi sender đã drop.
pub fn drain_channel(values: &[i32]) -> usize {
    todo!("Gửi các giá trị trong một scope rồi drop sender, đếm số thông điệp nhận được")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receives_values_in_order() {
        assert_eq!(round_trip(&[1, 2, 3]), vec![1, 2, 3]);
        assert!(round_trip(&[]).is_empty());
        assert_eq!(round_trip(&[0, -1]), vec![0, -1]);
    }

    #[test]
    fn collects_doubled_values_from_many_threads() {
        let mut result = fan_in(&[1, 2, 3]);
        result.sort();
        assert_eq!(result, vec![2, 4, 6]);
        assert!(fan_in(&[]).is_empty());
    }

    #[test]
    fn counts_messages_until_channel_closes() {
        assert_eq!(drain_channel(&[10, 20, 30]), 3);
        assert_eq!(drain_channel(&[]), 0);
    }
}
