//! Lesson 1 — tạo luồng, chờ kết quả và luồng có phạm vi (`scoped`).
//!
//! `thread::spawn` chạy closure trên luồng mới và trả về `JoinHandle`. Gọi
//! `join` để chờ luồng kết thúc; kết quả được bọc trong `Result` vì luồng có
//! thể panic. Khi cần mượn dữ liệu cục bộ, dùng `thread::scope` để đảm bảo các
//! luồng kết thúc trước khi dữ liệu bị giải phóng.

use std::sync::Barrier;
use std::thread::{self, JoinHandle};

/// Bài 1.1: tạo luồng nhân đôi `value` rồi trả kết quả.
pub fn spawn_double(value: i32) -> JoinHandle<i32> {
    todo!("Dùng thread::spawn với closure move tính value * 2")
}

/// Bài 1.2: luồng có thể panic, nên `join` trả `Result`.
///
/// Nếu `value` âm, luồng panic với thông điệp "negative input"; ngược lại trả giá trị.
pub fn spawn_checked(value: i32) -> Result<i32, String> {
    todo!("thread::spawn move; nếu value < 0 thì panic!, else trả value; join() rồi xử lý Err")
}

/// Bài 1.3: tính tổng một slice bằng luồng có phạm vi (mượn dữ liệu cục bộ).
///
/// `thread::scope` cho phép closure mượn `data` vì các luồng chắc chắn kết thúc
/// trước khi hàm trả về.
pub fn scoped_sum(data: &[i32]) -> i32 {
    todo!(
        "thread::scope(|s| {{ s.spawn(|| data.iter().sum::<i32>()).join().unwrap() }}) trả tổng"
    )
}

/// Bài 1.4: chạy `workers` luồng gặp nhau tại một `Barrier`.
///
/// Mỗi luồng chờ tại rào chắn; khi đủ số luồng, tất cả cùng được thả. Trả `true`
/// khi mọi luồng đã gặp nhau, `false` nếu không có luồng nào.
pub fn meet_at_barrier(workers: usize) -> bool {
    todo!(
        "Nếu workers == 0 trả false; tạo Barrier::new(workers), \
         mỗi luồng gọi wait() rồi join"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_worker_and_gets_its_result() {
        assert_eq!(spawn_double(4).join().unwrap(), 8);
        assert_eq!(spawn_double(-3).join().unwrap(), -6);
        assert_eq!(spawn_double(0).join().unwrap(), 0);
    }

    #[test]
    fn reports_panic_from_worker_thread() {
        assert_eq!(spawn_checked(10), Ok(10));
        assert!(spawn_checked(-1).is_err());
    }

    #[test]
    fn sums_borrowed_slice_in_scoped_threads() {
        assert_eq!(scoped_sum(&[1, 2, 3, 4]), 10);
        assert_eq!(scoped_sum(&[]), 0);
        assert_eq!(scoped_sum(&[-5, 5]), 0);
    }

    #[test]
    fn all_workers_meet_at_the_barrier() {
        assert!(meet_at_barrier(3));
        assert!(meet_at_barrier(1));
        assert!(!meet_at_barrier(0));
    }
}
