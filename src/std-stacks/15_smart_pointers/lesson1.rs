//! Lesson 1 — `Box<T>`, `Deref` và đệ quy qua heap.
//!
//! `Box<T>` sở hữu một giá trị được cấp phát trên heap; bản thân `Box` vẫn
//! được sở hữu theo quy tắc thông thường. `Deref` cho phép dùng `*box_value`
//! để truy cập giá trị bên trong. `Box` cũng hữu ích khi kích thước không biết
//! trước lúc biên dịch, ví dụ danh sách liên kết đệ quy.

/// Bài 1.1: bọc số nguyên trong `Box`.
pub fn boxed_number(value: i32) -> Box<i32> {
    todo!("Tạo Box chứa value")
}

/// Bài 1.2: đọc giá trị bên trong Box bằng phép giải tham chiếu.
pub fn read_box(value: &Box<i32>) -> i32 {
    todo!("Giải tham chiếu Box để lấy số nguyên")
}

/// Bài 1.3: tổng các số trong một hộp chứa một hộp khác (Box lồng nhau).
///
/// Kiểm tra việc giải tham chiếu nhiều lớp: `**Box<Box<i32>>`.
pub fn sum_nested(outer: &Box<Box<i32>>, extra: i32) -> i32 {
    todo!("Giải tham chiếu hai lớp để lấy số bên trong rồi cộng với extra")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_owns_a_value() {
        let value = boxed_number(42);
        assert_eq!(*value, 42);
    }

    #[test]
    fn reads_through_a_borrowed_box() {
        let value = Box::new(-7);
        assert_eq!(read_box(&value), -7);
        assert_eq!(*value, -7);
    }

    #[test]
    fn dereferences_nested_boxes_and_adds() {
        let nested = Box::new(Box::new(5));
        assert_eq!(sum_nested(&nested, 3), 8);
        assert_eq!(sum_nested(&Box::new(Box::new(-2)), 2), 0);
    }
}
