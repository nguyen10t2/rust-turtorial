//! Lesson 4 — Xây dựng kiểu implement `Iterator`.
//!
//! Iterator tùy chỉnh cần cung cấp `next`; sau đó các adapter tiêu chuẩn như
//! `collect`, `filter`, `skip` hoạt động tự động. Ví dụ: `Counter::new(3).collect::<Vec<_>>()`.

use std::usize;

#[derive(Debug, Clone)]
pub struct Counter {
    next: usize,
    end: usize,
}

impl Counter {
    /// Tạo bộ đếm từ 1 đến `end` (bao gồm); `end == 0` là iterator rỗng.
    pub fn new(end: usize) -> Self {
        todo!("Khởi tạo Self với next = 1 và end từ tham số")
    }
}

impl Iterator for Counter {
    type Item = usize;

    /// Bài 4.1: trả số tiếp theo hoặc `None` khi đã hết.
    fn next(&mut self) -> Option<Self::Item> {
        todo!("Nếu next > end trả None, ngược lại trả Some(next) rồi tăng next")
    }
}

/// Bài 4.2: tính tổng 1..=n thông qua `Counter` và iterator adapter.
pub fn sum_to(n: usize) -> usize {
    todo!("Dùng Counter::new(n).sum() để cộng dồn các giá trị 1..=n")
}

/// Bài 4.3: các số chẵn trong 1..=n, dùng `Counter` kết hợp adapter `filter`.
pub fn evens_in(n: usize) -> Vec<usize> {
    todo!("Counter::new(n).filter(|x| x % 2 == 0).collect() để giữ số chẵn")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iterator_stops_after_its_inclusive_end() {
        let mut counter = Counter::new(2);
        assert_eq!(counter.next(), Some(1));
        assert_eq!(counter.next(), Some(2));
        assert_eq!(counter.next(), None);
        assert_eq!(counter.next(), None);
    }

    #[test]
    fn collects_empty_and_non_empty_ranges() {
        assert_eq!(Counter::new(0).collect::<Vec<_>>(), Vec::<usize>::new());
        assert_eq!(Counter::new(4).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
        assert_eq!(sum_to(0), 0);
        assert_eq!(sum_to(5), 15);
    }

    #[test]
    fn filters_even_numbers_from_custom_iterator() {
        assert_eq!(evens_in(10), vec![2, 4, 6, 8, 10]);
        assert_eq!(evens_in(1), Vec::<usize>::new());
        assert_eq!(evens_in(0), Vec::<usize>::new());
    }
}
