//! Lesson 4 — `reduce`, `par_bridge`, `par_sort_by_key` và `any`.

use rayon::prelude::*;

/// Bài 4.1: nhân toàn bộ phần tử; slice rỗng trả 1.
pub fn product(values: &[i64]) -> i64 {
    todo!("dùng values.par_iter().copied().reduce(|| 1, |a, b| a * b)")
}

/// Bài 4.2: đếm số chẵn trong một iterator thường bằng `par_bridge`.
pub fn count_even(values: &[i64]) -> usize {
    todo!("dùng values.iter().copied().par_bridge().filter(|value| value % 2 == 0).count()")
}

/// Bài 4.3: sắp xếp tại chỗ theo giá trị tuyệt đối tăng dần.
pub fn sort_by_abs(values: &mut [i64]) {
    todo!("dùng values.par_sort_by_key(|value| value.abs())")
}

/// Bài 4.4: kiểm tra có phần tử âm nào không, dừng sớm khi tìm thấy.
pub fn has_negative(values: &[i64]) -> bool {
    todo!("dùng values.par_iter().any(|value| *value < 0)")
}

/// Bài 4.5: tính tổng các số lẻ bằng cách lọc song song.
pub fn sum_odd(values: &[i64]) -> i64 {
    todo!("dùng values.par_iter().filter(|value| *value % 2 != 0).sum()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_all_values() {
        assert_eq!(product(&[2, 3, 4]), 24);
        assert_eq!(product(&[]), 1);
        assert_eq!(product(&[-2, 3]), -6);
    }

    #[test]
    fn counts_even_values() {
        assert_eq!(count_even(&[1, 2, 4, 7]), 2);
        assert_eq!(count_even(&[]), 0);
    }

    #[test]
    fn sorts_by_absolute_value() {
        let mut values = [-5, 2, -1, 3];
        sort_by_abs(&mut values);
        assert_eq!(values, [-1, 2, 3, -5]);
    }

    #[test]
    fn detects_negatives_and_sums_odds() {
        assert!(has_negative(&[1, -1]));
        assert!(!has_negative(&[0, 2, 4]));
        assert_eq!(sum_odd(&[1, 2, 3, 4, -5]), -1);
        assert_eq!(sum_odd(&[]), 0);
    }
}
