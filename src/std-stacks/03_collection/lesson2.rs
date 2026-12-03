//! Lesson 2 — `Vec<T>`.
//!
//! `Vec<T>` là collection có thể thay đổi kích thước. Ngoài `push`/`pop`, Vec còn có
//! các method đặc trưng: `with_capacity`, `swap_remove`, `drain`, `retain`, `split_off`.

/// Bài 2.1: tạo Vec mới lặp lại mỗi phần tử đúng `times` lần, giữ thứ tự.
/// Dùng `with_capacity` để cấp phát trước; `times == 0` trả Vec rỗng.
pub fn repeat_each(values: &[i32], times: usize) -> Vec<i32> {
    todo!("tạo Vec::with_capacity(values.len() * times); mỗi giá trị push vào times lần")
}

/// Bài 2.2: xóa mọi phần tử bằng `target` và trả số phần tử đã xóa.
pub fn remove_all(values: &mut Vec<i32>, target: i32) -> usize {
    todo!("dùng retain giữ phần tử khác target; hiệu độ dài trước - sau là số đã xóa")
}

/// Bài 2.3: xóa phần tử tại `index` bằng `swap_remove` và trả giá trị vừa xóa.
/// `swap_remove` thay phần tử bị xóa bằng phần tử cuối; index không hợp lệ trả `None`.
pub fn remove_at(values: &mut Vec<i32>, index: usize) -> Option<i32> {
    todo!("kiểm tra index < len; hợp lệ trả Some(values.swap_remove(index)), ngược lại None")
}

/// Bài 2.4: xóa các phần tử trong đoạn `[from, to)` và trả chúng thành Vec mới.
pub fn drain_range(values: &mut Vec<i32>, from: usize, to: usize) -> Vec<i32> {
    todo!("dùng values.drain(from..to) rồi collect thành Vec")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_each_value_n_times() {
        assert_eq!(repeat_each(&[1, 2], 2), vec![1, 1, 2, 2]);
        assert!(repeat_each(&[1, 2], 0).is_empty());
        assert!(repeat_each(&[], 3).is_empty());
    }

    #[test]
    fn removes_all_matching_values() {
        let mut values = vec![1, 2, 2, 3, 2];
        assert_eq!(remove_all(&mut values, 2), 3);
        assert_eq!(values, vec![1, 3]);
        assert_eq!(remove_all(&mut values, 9), 0);
    }

    #[test]
    fn removes_at_index_via_swap() {
        let mut values = vec![10, 20, 30, 40];
        assert_eq!(remove_at(&mut values, 1), Some(20));
        assert_eq!(values, vec![10, 40, 30]);
        assert_eq!(remove_at(&mut values, 9), None);
    }

    #[test]
    fn drains_range_into_new_vec() {
        let mut values = vec![1, 2, 3, 4, 5];
        assert_eq!(drain_range(&mut values, 1, 4), vec![2, 3, 4]);
        assert_eq!(values, vec![1, 5]);
        assert_eq!(drain_range(&mut values, 0, 0), Vec::<i32>::new());
    }
}