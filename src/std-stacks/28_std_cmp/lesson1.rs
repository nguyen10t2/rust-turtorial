//! Lesson 1 — so sánh và sắp xếp với các hàm của `std::cmp`.

use std::cmp::{Ordering, Reverse};

/// Bài 1.1: sắp xếp giảm dần tại chỗ.
pub fn sort_desc(values: &mut [i32]) {
    todo!("dùng values.sort_by(|a, b| b.cmp(a)) hoặc sort_by_key(|value| Reverse(*value))")
}

/// Bài 1.2: giới hạn điểm trong khoảng 0..=100.
pub fn clamp_score(score: i32) -> i32 {
    todo!("dùng score.clamp(0, 100)")
}

/// Bài 1.3: so sánh hai chuỗi theo độ dài (không theo thứ tự từ điển).
pub fn compare_lengths(left: &str, right: &str) -> Ordering {
    todo!("dùng left.len().cmp(&right.len())")
}

/// Bài 1.4: trả tối đa ba giá trị lớn nhất, đã sắp xếp giảm dần.
pub fn top_three(values: &[i32]) -> Vec<i32> {
    todo!("clone values thành Vec, sắp xếp giảm dần, truncate(3) rồi trả")
}

/// Bài 1.5: trả giá trị nhỏ nhất và lớn nhất của slice; slice rỗng trả `None`.
pub fn min_max(values: &[i32]) -> Option<(i32, i32)> {
    todo!("dùng values.iter().min()? và max()?, dereference để trả (i32, i32)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_descending() {
        let mut values = [3, 1, 4, 1, 5];
        sort_desc(&mut values);
        assert_eq!(values, [5, 4, 3, 1, 1]);

        let mut empty: [i32; 0] = [];
        sort_desc(&mut empty);
        assert!(empty.is_empty());
    }

    #[test]
    fn clamps_scores_to_range() {
        assert_eq!(clamp_score(-10), 0);
        assert_eq!(clamp_score(50), 50);
        assert_eq!(clamp_score(120), 100);
    }

    #[test]
    fn compares_strings_by_length() {
        assert_eq!(compare_lengths("a", "bbb"), Ordering::Less);
        assert_eq!(compare_lengths("abc", "xyz"), Ordering::Equal);
        assert_eq!(compare_lengths("abcd", "xy"), Ordering::Greater);
    }

    #[test]
    fn keeps_top_three_values() {
        assert_eq!(top_three(&[1, 9, 3, 7, 5]), vec![9, 7, 5]);
        assert_eq!(top_three(&[2]), vec![2]);
        assert_eq!(top_three(&[]), Vec::<i32>::new());
    }

    #[test]
    fn finds_min_and_max() {
        assert_eq!(min_max(&[3, -1, 8]), Some((-1, 8)));
        assert_eq!(min_max(&[5]), Some((5, 5)));
        assert_eq!(min_max(&[]), None);
    }
}
