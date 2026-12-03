//! Lesson 1 — Array và slice.
//!
//! Array có độ dài cố định được lưu trong type (`[T; N]`). Slice `&[T]` mượn một
//! dãy liên tiếp và có thể trỏ vào array hoặc `Vec<T>`.

/// Bài 1.1: tính tổng array có độ dài bất kỳ.
pub fn sum_array<const N: usize>(values: &[i32; N]) -> i32 {
    todo!("cộng tất cả phần tử bằng values.iter().sum()")
}

/// Bài 1.2: trả về phần tử đầu/cuối; slice rỗng trả `None`.
pub fn first_last(values: &[i32]) -> Option<(i32, i32)> {
    todo!("slice rỗng trả None; ngược lại trả Some gồm phần tử đầu và cuối")
}

/// Bài 1.3: kiểm tra slice đã được sắp tăng dần (cho phép bằng nhau).
/// Slice rỗng hoặc một phần tử được xem là đã sắp.
pub fn is_sorted_ascending(values: &[i32]) -> bool {
    todo!("duyệt values.windows(2) và kiểm tra mọi cặp đều thoả w[0] <= w[1]")
}

/// Bài 1.4: xoay slice tại chỗ một bước sang trái (phần tử đầu về cuối).
pub fn rotate_left_once(values: &mut [i32]) {
    todo!("dùng values.rotate_left(1) để xoay tại chỗ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_fixed_size_arrays() {
        assert_eq!(sum_array(&[1, 2, 3]), 6);
        assert_eq!(sum_array::<0>(&[]), 0);
    }

    #[test]
    fn reads_slice_ends_safely() {
        assert_eq!(first_last(&[4, 8, 2]), Some((4, 2)));
        assert_eq!(first_last(&[9]), Some((9, 9)));
        assert_eq!(first_last(&[]), None);
    }

    #[test]
    fn checks_sorted_ascending() {
        assert!(is_sorted_ascending(&[1, 2, 2, 3]));
        assert!(is_sorted_ascending(&[]));
        assert!(is_sorted_ascending(&[5]));
        assert!(!is_sorted_ascending(&[2, 1]));
    }

    #[test]
    fn rotates_slice_left_in_place() {
        let mut values = [1, 2, 3, 4];
        rotate_left_once(&mut values);
        assert_eq!(values, [2, 3, 4, 1]);
        let mut single = [7];
        rotate_left_once(&mut single);
        assert_eq!(single, [7]);
    }
}