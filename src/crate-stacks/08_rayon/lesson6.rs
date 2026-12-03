//! Lesson 6 — `rayon::join`, `scope`, thread pool và `collect_into_vec`.

use std::sync::atomic::{AtomicI64, Ordering};

use rayon::prelude::*;
use rayon::{ThreadPoolBuilder, join, scope};

/// Bài 6.1: cộng dãy bằng chia để trị với `rayon::join`.
///
/// Gợi ý: viết hàm đệ quy riêng; slice có 0 hoặc 1 phần tử thì cộng trực tiếp,
/// ngược lại chia đôi rồi `join` hai nửa. `join` nằm trong `rayon::join`.
pub fn join_sum(values: &[i64]) -> i64 {
    todo!("viết hàm đệ quy dùng rayon::join để cộng hai nửa slice")
}

/// Bài 6.2: cộng song song bằng `scope` và `AtomicI64`.
pub fn scope_sum(values: &[i64]) -> i64 {
    todo!(
        "tạo AtomicI64::new(0), dùng rayon::scope spawn từng phần tử fetch_add, rồi load(Ordering::Relaxed)"
    )
}

/// Bài 6.3: chạy phép tính trên thread pool có số thread cho trước.
pub fn pool_sum(values: &[i64], threads: usize) -> i64 {
    todo!(
        "tạo ThreadPoolBuilder::new().num_threads(threads).build().unwrap(), rồi pool.install(|| values.par_iter().sum())"
    )
}

/// Bài 6.4: ghi kết quả `value * 3` vào Vec bằng `collect_into_vec`.
pub fn collect_into(values: &[i64]) -> Vec<i64> {
    todo!("tạo Vec, values.par_iter().map(|value| value * 3).collect_into_vec(&mut out), trả out")
}

/// Bài 6.5: mở rộng Vec bằng bình phương các giá trị, dùng `par_extend`.
pub fn extend_with_squares(values: &[i64]) -> Vec<i64> {
    todo!("tạo Vec, gọi out.par_extend(values.par_iter().map(|value| value * value))")
}

/// Bài 6.6: tìm một từ dài bằng `find_map_any`, trả `None` nếu không có.
pub fn first_long_word<'a>(words: &'a [String], min_len: usize) -> Option<&'a str> {
    todo!(
        "dùng words.par_iter().find_map_any(|word| (word.len() >= min_len).then_some(word.as_str()))"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_halves_recursively() {
        assert_eq!(join_sum(&[1, 2, 3, 4, 5]), 15);
        assert_eq!(join_sum(&[7]), 7);
        assert_eq!(join_sum(&[]), 0);
    }

    #[test]
    fn scopes_over_elements() {
        assert_eq!(scope_sum(&[1, 2, 3, 4]), 10);
        assert_eq!(scope_sum(&[]), 0);
        assert_eq!(scope_sum(&[-2, 2]), 0);
    }

    #[test]
    fn installs_work_on_custom_pool() {
        assert_eq!(pool_sum(&[1, 2, 3], 1), 6);
        assert_eq!(pool_sum(&[5, -1], 2), 4);
        assert_eq!(pool_sum(&[], 4), 0);
    }

    #[test]
    fn collects_and_extends() {
        assert_eq!(collect_into(&[1, 2, 3]), vec![3, 6, 9]);
        assert_eq!(collect_into(&[]), Vec::<i64>::new());
        assert_eq!(extend_with_squares(&[2, 3]), vec![4, 9]);
        assert_eq!(extend_with_squares(&[]), Vec::<i64>::new());
    }

    #[test]
    fn finds_a_long_word() {
        let words = vec!["a".to_string(), "rust".to_string()];
        assert_eq!(first_long_word(&words, 4), Some("rust"));
        assert_eq!(first_long_word(&words, 99), None);
    }
}
