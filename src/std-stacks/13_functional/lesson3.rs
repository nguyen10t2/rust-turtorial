//! Lesson 3 — `fold`, `scan` và tiêu thụ iterator.
//!
//! `fold` gom các phần tử từ một giá trị tích lũy ban đầu. `scan` giống `map`
//! nhưng mang theo trạng thái chạy qua từng phần tử. Iterator có thể không có
//! phần tử; giá trị khởi tạo vẫn được trả lại.

/// Bài 3.1: tổng các phần tử bằng iterator, không dùng vòng lặp tường minh.
pub fn sum(values: &[i64]) -> i64 {
    todo!("Gọi iter().sum() để gom tổng từ iterator")
}

/// Bài 3.2: dựng chuỗi tiền tố tích lũy — mỗi phần tử là tổng từ đầu tới vị trí đó.
///
/// Ví dụ `[1, 2, 3]` cho ra `["1", "3", "6"]` (mỗi số đổi thành chuỗi).
pub fn prefix_sums(values: &[i64]) -> Vec<String> {
    todo!(
        "Dùng iter().scan(0i64, |acc, &x| {{ *acc += x; Some(*acc) }}) \
         rồi map từng tổng qua .to_string()"
    )
}

/// Bài 3.3: đếm số từ không rỗng sau khi trim.
pub fn count_non_empty(words: &[&str]) -> usize {
    todo!("Filter bỏ từ rỗng sau trim rồi đếm bằng count()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_empty_and_non_empty_slices() {
        assert_eq!(sum(&[]), 0);
        assert_eq!(sum(&[i64::MAX, 0, i64::MIN]), -1);
        assert_eq!(sum(&[-2, 5]), 3);
    }

    #[test]
    fn builds_running_prefix_totals_as_strings() {
        assert_eq!(prefix_sums(&[1, 2, 3]), vec!["1", "3", "6"]);
        assert_eq!(prefix_sums(&[-1, 1]), vec!["-1", "0"]);
        assert!(prefix_sums(&[]).is_empty());
    }

    #[test]
    fn counts_only_words_with_content() {
        assert_eq!(count_non_empty(&["a", " ", " b ", ""]), 2);
        assert_eq!(count_non_empty(&[]), 0);
    }
}
