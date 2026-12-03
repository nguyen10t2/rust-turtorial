//! Lesson 2 — filter, sort và reduce song song.

use rayon::prelude::*;

/// Bài 2.1: lọc các số lớn hơn `threshold`, giữ thứ tự ban đầu.
pub fn above(values: &[i32], threshold: i32) -> Vec<i32> {
    todo!("dùng values.par_iter().filter(|value| **value > threshold).copied().collect()")
}

/// Bài 2.2: sắp xếp slice tại chỗ bằng thuật toán song song.
pub fn sort_parallel(values: &mut [i64]) {
    todo!("dùng values.par_sort_unstable()")
}

/// Bài 2.3: cộng độ dài các từ song song.
pub fn total_length(words: &[String]) -> usize {
    todo!("dùng words.par_iter().map(|word| word.len()).sum()")
}

/// Bài 2.4: nhân đôi mọi số rồi tính tổng, dùng pipeline song song.
pub fn sum_doubled(values: &[i64]) -> i64 {
    todo!("dùng values.par_iter().map(|value| value * 2).sum()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_above_threshold() {
        assert_eq!(above(&[1, 5, 2, 8, 3], 3), vec![5, 8]);
        assert_eq!(above(&[1, 2], 10), Vec::<i32>::new());
        assert_eq!(above(&[], 0), Vec::<i32>::new());
    }

    #[test]
    fn sorts_in_parallel() {
        let mut values = vec![5, 1, 4, 2, 3];
        sort_parallel(&mut values);
        assert_eq!(values, vec![1, 2, 3, 4, 5]);

        let mut empty: Vec<i64> = Vec::new();
        sort_parallel(&mut empty);
        assert!(empty.is_empty());
    }

    #[test]
    fn sums_word_lengths() {
        let words = vec!["rust".to_string(), "rayon".to_string()];
        assert_eq!(total_length(&words), 9);
        assert_eq!(total_length(&[]), 0);
    }

    #[test]
    fn sums_doubled_values() {
        assert_eq!(sum_doubled(&[1, 2, 3]), 12);
        assert_eq!(sum_doubled(&[]), 0);
    }
}
