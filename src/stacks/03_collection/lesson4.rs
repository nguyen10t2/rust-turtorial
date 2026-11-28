//! Lesson 4 — Iterator.
//!
//! Iterator cho phép xử lý tuần tự bằng `iter`, `zip`, `enumerate`, `chunks`,
//! `take_while`, `map`, `sum` mà không cần tự quản lý index. `iter()` mượn phần tử,
//! còn `into_iter()` có thể consume collection.

/// Bài 4.1: tính tổng tích theo cặp (dot product) của hai slice.
/// Hai slice khác độ dài trả `None`.
pub fn dot_product(a: &[i32], b: &[i32]) -> Option<i32> {
    todo!("kiểm tra hai độ dài bằng nhau; rồi a.iter().zip(b).map(|(x, y)| x * y).sum()")
}

/// Bài 4.2: trả về các vị trí (chỉ số) mà `target` xuất hiện trong slice.
pub fn positions_of(values: &[i32], target: i32) -> Vec<usize> {
    todo!("duyệt values.iter().enumerate(), lọc phần tử bằng target rồi lấy chỉ số collect thành Vec")
}

/// Bài 4.3: chia slice thành các khối `size` phần tử rồi tính tổng từng khối.
/// Giả sử `size >= 1`; khối cuối có thể ngắn hơn.
pub fn chunk_sums(values: &[i32], size: usize) -> Vec<i32> {
    todo!("duyệt values.chunks(size), tính tổng từng khối rồi collect thành Vec")
}

/// Bài 4.4: lấy các phần tử đầu tiên cho tới khi gặp số không dương đầu tiên.
pub fn take_while_positive(values: &[i32]) -> Vec<i32> {
    todo!("dùng values.iter().take_while(|v| **v > 0) rồi collect thành Vec")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_dot_product() {
        assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), Some(32));
        assert_eq!(dot_product(&[1, 2], &[1, 2, 3]), None);
        assert_eq!(dot_product(&[], &[]), Some(0));
    }

    #[test]
    fn finds_positions_of_target() {
        assert_eq!(positions_of(&[1, 2, 1, 3, 1], 1), vec![0, 2, 4]);
        assert!(positions_of(&[1, 2], 9).is_empty());
    }

    #[test]
    fn sums_fixed_size_chunks() {
        assert_eq!(chunk_sums(&[1, 2, 3, 4, 5], 2), vec![3, 7, 5]);
        assert_eq!(chunk_sums(&[1, 2, 3], 3), vec![6]);
        assert!(chunk_sums(&[], 2).is_empty());
    }

    #[test]
    fn stops_at_first_non_positive() {
        assert_eq!(take_while_positive(&[1, 2, -1, 3]), vec![1, 2]);
        assert_eq!(take_while_positive(&[-1, 2]), Vec::<i32>::new());
        assert_eq!(take_while_positive(&[1, 2, 3]), vec![1, 2, 3]);
    }
}