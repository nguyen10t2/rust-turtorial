//! Lesson 5 — `ParallelString`, `par_windows`, `par_iter_mut` và `try_reduce`.

use rayon::prelude::*;

/// Bài 5.1: đếm số từ trong chuỗi bằng `par_split_whitespace`.
pub fn word_count(text: &str) -> usize {
    todo!("dùng text.par_split_whitespace().count()")
}

/// Bài 5.2: trả độ dài từng dòng (không gồm ký tự xuống dòng).
pub fn line_lengths(text: &str) -> Vec<usize> {
    todo!("dùng text.par_lines().map(str::len).collect()")
}

/// Bài 5.3: đếm số lần xuất hiện của `letter` bằng `par_chars`.
pub fn count_letter(text: &str, letter: char) -> usize {
    todo!("dùng text.par_chars().filter(|ch| *ch == letter).count()")
}

/// Bài 5.4: tính tổng từng cửa sổ trượt kích thước `size`.
pub fn window_sums(values: &[i64], size: usize) -> Vec<i64> {
    todo!("dùng values.par_windows(size).map(|window| window.iter().sum()).collect()")
}

/// Bài 5.5: nhân đôi từng phần tử tại chỗ bằng `par_iter_mut`.
pub fn double_all(values: &mut [i64]) {
    todo!("dùng values.par_iter_mut().for_each(|value| *value *= 2)")
}

/// Bài 5.6: nhân toàn bộ phần tử, dừng và trả `None` nếu tràn số.
pub fn checked_product(values: &[i64]) -> Option<i64> {
    todo!("dùng values.par_iter().copied().map(Some).try_reduce(|| 1, |a, b| a.checked_mul(b))")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_and_lines() {
        assert_eq!(word_count("  rust  rayon\tparallel\n"), 3);
        assert_eq!(word_count(""), 0);
        assert_eq!(line_lengths("ab\ncde\n\n"), vec![2, 3, 0]);
        assert_eq!(line_lengths(""), Vec::<usize>::new());
    }

    #[test]
    fn counts_letters_in_parallel() {
        assert_eq!(count_letter("banana", 'a'), 3);
        assert_eq!(count_letter("banana", 'z'), 0);
        assert_eq!(count_letter("", 'a'), 0);
    }

    #[test]
    fn sums_sliding_windows() {
        assert_eq!(window_sums(&[1, 2, 3, 4], 2), vec![3, 5, 7]);
        assert_eq!(window_sums(&[1, 2, 3], 3), vec![6]);
        assert_eq!(window_sums(&[1, 2], 3), Vec::<i64>::new());
    }

    #[test]
    fn doubles_values_in_place() {
        let mut values = [1, -2, 3];
        double_all(&mut values);
        assert_eq!(values, [2, -4, 6]);

        let mut empty: [i64; 0] = [];
        double_all(&mut empty);
    }

    #[test]
    fn detects_overflow_while_multiplying() {
        assert_eq!(checked_product(&[2, 3, 4]), Some(24));
        assert_eq!(checked_product(&[]), Some(1));
        assert_eq!(checked_product(&[-2, 3]), Some(-6));
        assert_eq!(checked_product(&[i64::MAX, 2]), None);
    }
}
