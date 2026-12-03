//! Lesson 3 — parallel range, `par_chunks`, `flat_map` và `find_any`.

use rayon::prelude::*;

/// Bài 3.1: tính tổng bình phương các số `1..=n` song song.
pub fn sum_squares(n: u64) -> u128 {
    todo!("dùng (1..=n).into_par_iter().map(|value| (value as u128) * (value as u128)).sum()")
}

/// Bài 3.2: chia slice thành từng chunk `size` phần tử rồi tính tổng mỗi chunk.
pub fn chunk_sums(values: &[i64], size: usize) -> Vec<i64> {
    todo!("dùng values.par_chunks(size).map(|chunk| chunk.iter().sum()).collect()")
}

/// Bài 3.3: làm phẳng `Vec<Vec<i32>>` song song, giữ thứ tự.
pub fn flatten_parallel(rows: &[Vec<i32>]) -> Vec<i32> {
    todo!("dùng rows.par_iter().flat_map_iter(|row| row.iter().copied()).collect()")
}

/// Bài 3.4: tìm một từ có độ dài ít nhất `min_len`; không có trả `None`.
pub fn find_long_word<'a>(words: &'a [String], min_len: usize) -> Option<&'a String> {
    todo!("dùng words.par_iter().find_any(|word| word.len() >= min_len)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_squares_in_parallel() {
        assert_eq!(sum_squares(0), 0);
        assert_eq!(sum_squares(1), 1);
        assert_eq!(sum_squares(4), 30);
    }

    #[test]
    fn sums_chunks() {
        assert_eq!(chunk_sums(&[1, 2, 3, 4, 5], 2), vec![3, 7, 5]);
        assert_eq!(chunk_sums(&[], 3), Vec::<i64>::new());
    }

    #[test]
    fn flattens_rows_in_order() {
        let rows = vec![vec![1, 2], vec![], vec![3]];
        assert_eq!(flatten_parallel(&rows), vec![1, 2, 3]);
    }

    #[test]
    fn finds_a_matching_word() {
        let words = vec!["a".to_string(), "rust".to_string(), "rayon".to_string()];
        let found = find_long_word(&words, 4).unwrap();
        assert!(found.len() >= 4);
        assert!(words.contains(found));
        assert_eq!(find_long_word(&words, 99), None);
    }
}
