//! Lesson 1 — `Result<T, E>`.
//!
//! `Result` có `Ok(value)` và `Err(error)`. Bài tập dùng lỗi domain cụ thể để phân
//! biệt input không phải số và số không hợp lệ, kèm combinators `map`, `map_err`,
//! `and_then` và `collect`.

#[derive(Debug, PartialEq, Eq)]
pub enum PositiveNumberError {
    NotANumber,
    NotPositive,
}

/// Bài 1.1: parse chuỗi thành số nguyên dương.
pub fn parse_positive(input: &str) -> Result<u32, PositiveNumberError> {
    todo!("parse u32, map_err thành NotANumber với ?; nếu bằng 0 trả Err NotPositive, ngược lại Ok")
}

/// Bài 1.2: tính phần trăm `part/total*100` làm tròn xuống, lỗi khi total = 0.
pub fn percent(part: u32, total: u32) -> Result<u32, PositiveNumberError> {
    todo!("nếu total == 0 trả Err NotPositive (dùng làm lỗi chia zero); ngược lại Ok(part*100/total)")
}

/// Bài 1.3: parse danh sách chuỗi, dừng ngay ở chuỗi sai đầu tiên.
pub fn parse_all(inputs: &[&str]) -> Result<Vec<u32>, PositiveNumberError> {
    todo!("inputs.iter().map(|s| parse_positive(s)).collect() — collect vào Result<Vec<_>, _>")
}

/// Bài 1.4: đọc biến môi trường kiểu số nguyên dương, lỗi khi thiếu hoặc sai định dạng.
pub fn env_positive(name: &str) -> Result<u32, PositiveNumberError> {
    todo!("std::env::var(name) → map_err thành NotANumber khi Err, rồi and_then(parse_positive)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_success_and_errors() {
        assert_eq!(parse_positive("42"), Ok(42));
        assert_eq!(parse_positive("abc"), Err(PositiveNumberError::NotANumber));
        assert_eq!(parse_positive("0"), Err(PositiveNumberError::NotPositive));
    }

    #[test]
    fn rejects_zero_total() {
        assert_eq!(percent(1, 4), Ok(25));
        assert_eq!(percent(3, 3), Ok(100));
        assert_eq!(percent(1, 0), Err(PositiveNumberError::NotPositive));
    }

    #[test]
    fn stops_at_first_bad_input() {
        assert_eq!(parse_all(&["1", "2", "3"]), Ok(vec![1, 2, 3]));
        assert_eq!(
            parse_all(&["1", "x"]),
            Err(PositiveNumberError::NotANumber)
        );
        assert_eq!(
            parse_all(&["1", "0"]),
            Err(PositiveNumberError::NotPositive)
        );
        assert_eq!(parse_all(&[]), Ok(vec![]));
    }

    #[test]
    fn maps_missing_env_to_not_a_number() {
        // Không set biến môi trường → luôn lỗi NotANumber.
        let name = "LESSON07_MISSING_ENV_VAR";
        assert_eq!(
            env_positive(name),
            Err(PositiveNumberError::NotANumber)
        );
    }
}
