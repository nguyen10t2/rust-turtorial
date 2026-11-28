//! Lesson 2 — Toán tử `?` và lan truyền lỗi.
//!
//! `?` trả sớm `Err` từ hàm hiện tại; kiểu lỗi của biểu thức phải tương thích với
//! kiểu `Result` hàm trả về. Với nhiều nguồn lỗi, dùng `From` để tự convert.

use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// Sai định dạng số.
    BadNumber,
    /// Giá trị nằm ngoài khoảng cho phép.
    OutOfRange { value: i32, lo: i32, hi: i32 },
}

impl From<ParseIntError> for ConfigError {
    fn from(_: ParseIntError) -> Self {
        ConfigError::BadNumber
    }
}

/// Bài 2.1: parse hai chuỗi số nguyên rồi cộng; dùng `?` để lan truyền lỗi.
pub fn sum_parsed(left: &str, right: &str) -> Result<i32, ConfigError> {
    todo!("parse hai chuỗi thành i32 bằng left.parse()? và right.parse()?, From sẽ tự convert ParseIntError, rồi cộng và trả Ok")
}

/// Bài 2.2: đọc nhiệt độ và kiểm tra trong khoảng [-50, 60].
pub fn parse_temperature(input: &str) -> Result<i32, ConfigError> {
    todo!("parse i32 bằng ?; nếu ngoài [-50, 60] trả Err OutOfRange {{ value, lo: -50, hi: 60 }}")
}

/// Bài 2.3: cộng nhiều số, trả tổng nếu tất cả hợp lệ.
pub fn sum_all(inputs: &[&str]) -> Result<i32, ConfigError> {
    todo!("vòng lặp cộng dồn, mỗi phần tử dùng inputs[i].parse()? để lan truyền lỗi")
}

/// Bài 2.4: chuyển Result thành Option — bỏ qua lỗi và chỉ giữ giá trị.
pub fn value_or_none(input: &str) -> Option<i32> {
    todo!("parse_temperature(input).ok() để biến Result thành Option, lỗi được bỏ qua")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_parsed_values() {
        assert_eq!(sum_parsed("12", "30"), Ok(42));
        assert_eq!(sum_parsed("-5", "5"), Ok(0));
        assert_eq!(sum_parsed("12", "x"), Err(ConfigError::BadNumber));
        assert_eq!(sum_parsed("x", "30"), Err(ConfigError::BadNumber));
    }

    #[test]
    fn validates_temperature_range() {
        assert_eq!(parse_temperature("-50"), Ok(-50));
        assert_eq!(parse_temperature("60"), Ok(60));
        assert_eq!(
            parse_temperature("61"),
            Err(ConfigError::OutOfRange {
                value: 61,
                lo: -50,
                hi: 60
            })
        );
        assert_eq!(
            parse_temperature("-51"),
            Err(ConfigError::OutOfRange {
                value: -51,
                lo: -50,
                hi: 60
            })
        );
        assert_eq!(parse_temperature("hot"), Err(ConfigError::BadNumber));
    }

    #[test]
    fn sums_sequence_of_numbers() {
        assert_eq!(sum_all(&["1", "2", "3"]), Ok(6));
        assert_eq!(sum_all(&[]), Ok(0));
        assert_eq!(sum_all(&["1", "x"]), Err(ConfigError::BadNumber));
    }

    #[test]
    fn drops_errors_when_converting_to_option() {
        assert_eq!(value_or_none("20"), Some(20));
        assert_eq!(value_or_none("100"), None);
        assert_eq!(value_or_none("x"), None);
    }
}
