//! Lesson 2 — Test lỗi bằng `Result`, `?` và `#[should_panic]`.
//!
//! Một test có thể trả `Result<(), E>` để dùng `?`. Bài tập này kiểm tra cả
//! thành công lẫn thông báo lỗi, thay vì chỉ xác nhận chương trình không panic.
//! Với lỗi không thể khôi phục, `panic!` là lựa chọn đúng và được test bằng
//! `#[should_panic]`.

use std::num::ParseIntError;

/// Bài 2.1: phân tích số nguyên dương; chuỗi rỗng/sai định dạng và số <= 0 là lỗi.
pub fn parse_positive(input: &str) -> Result<u32, String> {
    todo!("Phân tích số và trả thông báo có ích cho từng nhóm lỗi")
}

/// Bài 2.2: cộng hai chuỗi số, lan truyền lỗi parse bằng `?`.
///
/// Trả tổng nếu cả hai chuỗi đều parse được thành `i32`.
pub fn add_parsed(left: &str, right: &str) -> Result<i32, ParseIntError> {
    todo!("Dùng left.parse::<i32>()? cộng right.parse::<i32>()? để lan truyền lỗi")
}

/// Bài 2.3: phần tử tại chỉ số `index`; panic nếu ngoài phạm vi.
///
/// Đây là lỗi lập trình (vi phạm hợp đồng), nên panic thay vì trả `Result`.
pub fn element_at(slice: &[i32], index: usize) -> i32 {
    todo!("Nếu index >= slice.len() thì panic!, ngược lại trả slice[index]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_positive_integers() {
        assert_eq!(parse_positive("42"), Ok(42));
        assert!(parse_positive("0").is_err());
        assert!(parse_positive("-1").is_err());
        assert!(parse_positive("").is_err());
        assert!(parse_positive("abc").is_err());
        assert!(parse_positive("4294967296").is_err());
    }

    #[test]
    fn adds_parsed_values_and_propagates_errors() -> Result<(), ParseIntError> {
        assert_eq!(add_parsed("3", "4")?, 7);
        assert_eq!(add_parsed("-2", "2")?, 0);
        assert!(add_parsed("x", "1").is_err());
        Ok(())
    }

    #[test]
    fn returns_element_at_valid_index() {
        let data = [10, 20, 30];
        assert_eq!(element_at(&data, 0), 10);
        assert_eq!(element_at(&data, 2), 30);
    }

    #[test]
    #[should_panic(expected = "index out of range")]
    fn panics_on_out_of_range_index() {
        element_at(&[1, 2, 3], 5);
    }
}
