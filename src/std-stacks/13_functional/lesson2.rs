//! Lesson 2 — Iterator adapter: `enumerate`, `zip`, `windows`.
//!
//! Adapter tạo iterator lười; chỉ khi tiêu thụ như `collect` thì phép biến đổi
//! mới chạy. Mỗi adapter có mục đích riêng: `enumerate` gắn chỉ số, `zip` ghép
//! hai iterator, `windows` tạo các cửa sổ trượt trên slice.

/// Bài 2.1: giữ các số chẵn theo thứ tự và bình phương chúng.
pub fn even_squares(values: &[i32]) -> Vec<i32> {
    todo!("Dùng iter().filter giữ số chẵn, rồi map bình phương và collect")
}

/// Bài 2.2: trả chỉ số (bắt đầu từ 0) của mọi phần tử âm.
///
/// `enumerate` cho cặp `(index, &value)`; chỉ giữ cặp có giá trị âm.
pub fn negative_positions(values: &[i32]) -> Vec<usize> {
    todo!("Dùng iter().enumerate(), filter giữ phần tử âm, map lấy chỉ số rồi collect")
}

/// Bài 2.3: ghép từng cặp phần tử cùng vị trí thành chuỗi "left-right".
///
/// Hai slice có thể dài khác nhau; `zip` dừng ở iterator ngắn hơn.
pub fn zip_join(left: &[&str], right: &[&str]) -> Vec<String> {
    todo!("Dùng left.iter().zip(right.iter()) rồi map thành format!(\"{{}}-{{}}\", l, r)")
}

/// Bài 2.4: giá trị lớn nhất trong mỗi cửa sổ trượt độ dài `k`.
///
/// Trả vec rỗng nếu `k == 0` hoặc slice ngắn hơn `k`. Mỗi cửa sổ là một `&[i32]`.
pub fn window_max(values: &[i32], k: usize) -> Vec<i32> {
    todo!("Dùng values.windows(k).map(|w| *w.iter().max().unwrap()).collect()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_empty_and_negative_numbers() {
        assert_eq!(even_squares(&[1, 2, -4, 3, 0]), vec![4, 16, 0]);
        assert!(even_squares(&[]).is_empty());
    }

    #[test]
    fn returns_positions_of_negative_values() {
        assert_eq!(negative_positions(&[3, -1, 0, -5, 2]), vec![1, 3]);
        assert!(negative_positions(&[1, 2, 3]).is_empty());
        assert!(negative_positions(&[]).is_empty());
    }

    #[test]
    fn zips_up_to_the_shorter_iterator() {
        assert_eq!(
            zip_join(&["a", "b"], &["1", "2", "3"]),
            vec!["a-1", "b-2"]
        );
        assert!(zip_join(&[], &["1"]).is_empty());
    }

    #[test]
    fn computes_sliding_window_maximums() {
        assert_eq!(window_max(&[1, 5, 3, 8, 2], 3), vec![5, 8, 8]);
        assert_eq!(window_max(&[4, 2], 2), vec![4]);
        assert!(window_max(&[1, 2], 0).is_empty());
        assert!(window_max(&[1], 3).is_empty());
    }
}
