//! Lesson 3 — chia sẻ trạng thái với `Arc<Mutex<T>>`.
//!
//! `Arc<T>` đếm chủ sở hữu an toàn giữa các luồng; `Mutex<T>` chỉ cho phép
//! một luồng truy cập dữ liệu mutable tại một thời điểm. Khóa được mở khi
//! guard bị drop, kể cả khi rời khỏi scope thông thường.

use std::sync::{Arc, Mutex};
use std::thread;

/// Bài 3.1: khởi chạy `workers` luồng, mỗi luồng tăng bộ đếm một lần.
pub fn count_in_threads(workers: usize) -> i32 {
    todo!("Chia sẻ Mutex qua Arc, tăng trong từng luồng rồi join")
}

/// Bài 3.2: các luồng cộng một slice số vào tổng chung qua `Arc<Mutex<i64>>`.
///
/// Chia `data` thành các phần theo luồng (mỗi luồng nhận một slice rời nhau);
/// mỗi luồng cộng phần của mình vào tổng chung. Trả tổng cuối.
pub fn parallel_sum(data: &[i64], workers: usize) -> i64 {
    todo!(
        "Chia data thành workers phần bằng chunks, mỗi luồng cộng phần của mình \
         vào Arc<Mutex<i64>>, join rồi trả tổng"
    )
}

/// Bài 3.3: ghi kết quả của mỗi luồng vào một `Vec` dùng chung qua `Arc<Mutex<Vec<T>>>`.
///
/// Thứ tự trong Vec không đảm bảo; hàm trả Vec đã sắp xếp để dễ kiểm tra.
pub fn collect_labels(labels: &[&str]) -> Vec<String> {
    todo!("Mỗi luồng push một nhãn vào Vec dùng chung rồi trả Vec đã sort")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_all_worker_updates() {
        assert_eq!(count_in_threads(4), 4);
        assert_eq!(count_in_threads(1), 1);
    }

    #[test]
    fn zero_workers_leaves_count_unchanged() {
        assert_eq!(count_in_threads(0), 0);
    }

    #[test]
    fn sums_slices_across_threads() {
        let data: Vec<i64> = (1..=10).collect();
        assert_eq!(parallel_sum(&data, 3), 55);
        assert_eq!(parallel_sum(&[], 2), 0);
        assert_eq!(parallel_sum(&[-5, 5], 2), 0);
    }

    #[test]
    fn collects_and_sorts_shared_labels() {
        assert_eq!(
            collect_labels(&["b", "a", "c"]),
            vec![
                String::from("a"),
                String::from("b"),
                String::from("c")
            ]
        );
        assert!(collect_labels(&[]).is_empty());
    }
}
