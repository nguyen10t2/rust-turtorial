//! Lesson 1 — `par_iter`, `map` và `sum`.
//!
//! Rayon chia dữ liệu thành các chunk và xử lý trên thread pool. Code song song
//! vẫn giữ API gần giống iterator thường, nhưng closure phải `Send + Sync` khi
//! cần thiết và không được sửa dữ liệu dùng chung nếu không đồng bộ.

use rayon::prelude::*;

/// Bài 1.1: tính tổng song song.
pub fn sum_parallel(values: &[i64]) -> i64 {
    todo!("dùng values.par_iter().sum()")
}

/// Bài 1.2: bình phương từng phần tử theo thứ tự ban đầu.
pub fn squares(values: &[i64]) -> Vec<i64> {
    todo!("dùng values.par_iter().map(|value| value * value).collect()")
}

/// Bài 1.3: tìm giá trị lớn nhất song song; slice rỗng trả `None`.
pub fn max_parallel(values: &[i64]) -> Option<i64> {
    todo!("dùng values.par_iter().max().copied()")
}

/// Bài 1.4: đếm số phần tử thoả điều kiện.
pub fn count_positive(values: &[i64]) -> usize {
    todo!("dùng values.par_iter().filter(|value| **value > 0).count()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_in_parallel() {
        let values: Vec<i64> = (1..=1000).collect();
        assert_eq!(sum_parallel(&values), 500_500);
        assert_eq!(sum_parallel(&[]), 0);
    }

    #[test]
    fn maps_values_preserving_order() {
        assert_eq!(squares(&[1, 2, 3, 4]), vec![1, 4, 9, 16]);
        assert_eq!(squares(&[]), Vec::<i64>::new());
    }

    #[test]
    fn finds_maximum() {
        assert_eq!(max_parallel(&[3, -1, 8, 2]), Some(8));
        assert_eq!(max_parallel(&[-5, -2]), Some(-2));
        assert_eq!(max_parallel(&[]), None);
    }

    #[test]
    fn counts_matching_values() {
        assert_eq!(count_positive(&[-2, 0, 3, 5]), 2);
        assert_eq!(count_positive(&[]), 0);
    }
}
