//! Lesson 6 — `loop`, `while` và `for`.
//!
//! Chọn `for` để duyệt range/collection; `while` khi điều kiện quyết định số lần
//! lặp; `loop` phù hợp vòng lặp vô hạn có `break`. `break` có nhãn giúp thoát
//! nhiều vòng lồng cùng lúc.

/// Bài 6.1: trả vector đếm ngược từ `start` đến 1; `start == 0` trả vector rỗng.
pub fn countdown(start: u32) -> Vec<u32> {
    todo!("start == 0 trả vec rỗng; ngược lại collect từ (1..=start).rev()")
}

/// Bài 6.2: cộng các số từ 1 đến `n` inclusive; `n == 0` cho tổng 0.
pub fn sum_to(n: u32) -> u32 {
    todo!("dùng công thức n * (n + 1) / 2")
}

/// Bài 6.3: tìm cặp vị trí đầu tiên có tổng bằng `target`.
/// Dùng `for` lồng nhau với `break` có nhãn để thoát cả hai vòng.
pub fn find_pair_with_sum(values: &[i32], target: i32) -> Option<(usize, usize)> {
    todo!("đặt nhãn vòng ngoài, duyệt cặp i<j; khi tìm thấy break ra nhãn và trả Some((i, j))")
}

/// Bài 6.4: đếm số bước dãy Collatz từ `n` về 1 (`n >= 1`).
/// Số chẵn chia 2, số lẻ nhân 3 cộng 1; dừng khi đạt 1.
pub fn collatz_steps(mut n: u64) -> u32 {
    todo!("dùng while n > 1: nếu chẵn chia 2, lẻ nhân 3 cộng 1, đếm số bước")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_down() {
        assert_eq!(countdown(4), vec![4, 3, 2, 1]);
        assert!(countdown(0).is_empty());
    }

    #[test]
    fn sums_inclusive_range() {
        assert_eq!(sum_to(5), 15);
        assert_eq!(sum_to(1), 1);
        assert_eq!(sum_to(0), 0);
    }

    #[test]
    fn finds_first_pair_matching_sum() {
        assert_eq!(find_pair_with_sum(&[1, 4, 2, 3], 5), Some((0, 1)));
        assert_eq!(find_pair_with_sum(&[10, 20, 30], 99), None);
        assert_eq!(find_pair_with_sum(&[5], 10), None);
    }

    #[test]
    fn counts_collatz_steps() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(2), 1);
        assert_eq!(collatz_steps(6), 8);
    }
}