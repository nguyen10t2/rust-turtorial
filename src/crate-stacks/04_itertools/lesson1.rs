//! Lesson 1 — `tuple_windows`, `unique` và `counts`.
//!
//! `itertools::Itertools` thêm nhiều method cho mọi iterator. Các bài dưới đây
//! là những adapter hay gặp nhất khi xử lý dữ liệu dạng dãy.

use std::collections::HashMap;

use itertools::Itertools;

/// Bài 1.1: tính tổng từng cặp phần tử liền kề.
///
/// Ví dụ `[1, 2, 3, 4]` → `[3, 5, 7]`; slice ít hơn 2 phần tử trả Vec rỗng.
pub fn pair_sums(values: &[i32]) -> Vec<i32> {
    todo!("dùng values.iter().copied().tuple_windows().map(|(a, b)| a + b).collect()")
}

/// Bài 1.2: giữ lần xuất hiện đầu tiên của mỗi giá trị.
pub fn unique(values: &[i32]) -> Vec<i32> {
    todo!("dùng values.iter().copied().unique().collect()")
}

/// Bài 1.3: đếm số lần xuất hiện của từng từ.
pub fn word_counts<'a>(words: &[&'a str]) -> HashMap<&'a str, usize> {
    todo!("dùng words.iter().copied().counts()")
}

/// Bài 1.4: nối các phần tử bằng dấu phẩy và khoảng trắng.
pub fn join_numbers(values: &[i32]) -> String {
    todo!("dùng values.iter().map(i32::to_string).join(\", \")")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_adjacent_pairs() {
        assert_eq!(pair_sums(&[1, 2, 3, 4]), vec![3, 5, 7]);
        assert_eq!(pair_sums(&[5]), Vec::<i32>::new());
        assert_eq!(pair_sums(&[]), Vec::<i32>::new());
    }

    #[test]
    fn keeps_first_occurrence_order() {
        assert_eq!(unique(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
        assert_eq!(unique(&[]), Vec::<i32>::new());
    }

    #[test]
    fn counts_words() {
        let counts = word_counts(&["a", "b", "a", "c", "a"]);
        assert_eq!(counts.get("a"), Some(&3));
        assert_eq!(counts.get("b"), Some(&1));
        assert_eq!(counts.get("missing"), None);
        assert!(word_counts(&[]).is_empty());
    }

    #[test]
    fn joins_values_with_separator() {
        assert_eq!(join_numbers(&[1, 2, 3]), "1, 2, 3");
        assert_eq!(join_numbers(&[42]), "42");
        assert_eq!(join_numbers(&[]), "");
    }
}
