//! Lesson 1 — `thiserror` cho error type của thư viện/domain.
//!
//! `thiserror` sinh implementation `Display` và `Error` từ attribute, phù hợp khi
//! bạn muốn người gọi code match được từng loại lỗi cụ thể.

use std::collections::HashMap;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("missing key: {0}")]
    Missing(&'static str),

    #[error("invalid number: {0}")]
    InvalidNumber(#[from] std::num::ParseIntError),

    #[error("out of range: {value}")]
    OutOfRange { value: u32 },
}

/// Bài 1.1: lấy giá trị bắt buộc từ map, thiếu thì trả `Missing`.
pub fn require_field<'a>(
    values: &'a HashMap<String, String>,
    key: &'static str,
) -> Result<&'a str, AppError> {
    todo!("dùng values.get(key).map(String::as_str).ok_or(AppError::Missing(key))")
}

/// Bài 1.2: parse port trong khoảng 1..=65535.
///
/// Lỗi parse tự chuyển thành `InvalidNumber` nhờ `#[from]` và toán tử `?`.
pub fn parse_port(input: &str) -> Result<u16, AppError> {
    todo!("parse u32 bằng input.parse()?; nếu kết quả bằng 0 hoặc lớn hơn 65535 trả OutOfRange")
}

/// Bài 1.3: lấy `PORT` từ map rồi parse; thiếu key hoặc sai đều trả `AppError`.
pub fn port_from_map(values: &HashMap<String, String>) -> Result<u16, AppError> {
    todo!("dùng require_field(values, \"PORT\")? rồi parse_port(...)")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect()
    }

    #[test]
    fn requires_existing_field() {
        let values = map(&[("HOST", "localhost")]);
        assert_eq!(require_field(&values, "HOST").unwrap(), "localhost");
        assert!(matches!(
            require_field(&values, "PORT"),
            Err(AppError::Missing("PORT"))
        ));
    }

    #[test]
    fn parses_ports_and_reports_range_errors() {
        assert_eq!(parse_port("8080").unwrap(), 8080);
        assert_eq!(parse_port("1").unwrap(), 1);
        assert_eq!(parse_port("65535").unwrap(), 65535);
        assert!(matches!(
            parse_port("0"),
            Err(AppError::OutOfRange { value: 0 })
        ));
        assert!(matches!(
            parse_port("70000"),
            Err(AppError::OutOfRange { value: 70000 })
        ));
        assert!(matches!(parse_port("abc"), Err(AppError::InvalidNumber(_))));
    }

    #[test]
    fn displays_errors_with_context() {
        assert_eq!(AppError::Missing("HOST").to_string(), "missing key: HOST");
        assert_eq!(
            parse_port("99999").unwrap_err().to_string(),
            "out of range: 99999"
        );
    }

    #[test]
    fn parses_port_from_map() {
        assert_eq!(port_from_map(&map(&[("PORT", "3000")])).unwrap(), 3000);
        assert!(port_from_map(&map(&[])).is_err());
        assert!(port_from_map(&map(&[("PORT", "nope")])).is_err());
    }
}
