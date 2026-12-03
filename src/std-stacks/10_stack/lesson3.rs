//! Lesson 3 — Tính biểu thức hậu tố (Reverse Polish Notation).
//!
//! Khi gặp số thì push; gặp toán tử thì pop toán hạng phải trước, toán hạng trái
//! sau. Bài tập luyện stack, enum và Result.

use crate::std_stacks::stack::lesson1::Stack;

#[derive(Debug, PartialEq, Eq)]
pub enum RpnError {
    InvalidToken,
    NotEnoughOperands,
    DivisionByZero,
    ExtraOperands,
}

/// Bài 3.1: tính biểu thức gồm số `i64` và toán tử `+ - * /`, phân tách bằng space.
/// Phép chia là chia số nguyên theo Rust. Báo lỗi với token sai, thiếu/thừa toán
/// hạng hoặc chia 0. Ví dụ: `eval("2 3 + 4 *") == Ok(20)`.
pub fn eval(expression: &str) -> Result<i64, RpnError> {
    todo!(
        "duyệt từng token (split_whitespace): số thì push; toán tử thì pop 2 toán hạng \
         (b rồi a), tính checked_add/sub/mul/div, chia 0 trả DivisionByZero, sai token \
         trả InvalidToken rồi push kết quả; cuối cùng stack phải còn đúng 1 phần tử"
    )
}

/// Bài 3.2: đổi biểu thức hậu tố về dạng trung tố có ngoặc đầy đủ.
///
/// Ý tưởng đối xứng với `eval`: gặp số thì push chuỗi; gặp toán tử thì pop hai chuỗi
/// `b` rồi `a`, tạo `"(a op b)"` và push lại. Báo lỗi khi token sai, thiếu hoặc thừa
/// toán hạng. Ví dụ: `to_infix("2 3 + 4 *") == Ok("(2 + 3) * 4")`.
pub fn to_infix(expression: &str) -> Result<String, RpnError> {
    todo!(
        "dùng Stack<String>: số thì push biểu diễn của nó; toán tử thì pop b rồi a và \
         push format!(\"({{a}} {{op}} {{b}})\"); sai token trả InvalidToken; cuối cùng stack \
         phải còn đúng 1 phần tử, nếu không trả ExtraOperands"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_postfix_expressions() {
        assert_eq!(eval("2 3 + 4 *"), Ok(20));
        assert_eq!(eval("8 2 / 3 -"), Ok(1));
        assert_eq!(eval("5 9 -"), Ok(-4));
        assert_eq!(eval("7"), Ok(7));
        assert_eq!(eval("3 4 5 * +"), Ok(23));
    }

    #[test]
    fn reports_invalid_postfix_expressions() {
        assert_eq!(eval("2 +"), Err(RpnError::NotEnoughOperands));
        assert_eq!(eval("2 0 /"), Err(RpnError::DivisionByZero));
        assert_eq!(eval("2 nope +"), Err(RpnError::InvalidToken));
        assert_eq!(eval("1 2"), Err(RpnError::ExtraOperands));
        assert_eq!(eval(""), Err(RpnError::NotEnoughOperands));
    }

    #[test]
    fn converts_postfix_to_parenthesized_infix() {
        assert_eq!(to_infix("2 3 + 4 *"), Ok(String::from("(2 + 3) * 4")));
        assert_eq!(to_infix("8 2 /"), Ok(String::from("8 / 2")));
        assert_eq!(to_infix("5"), Ok(String::from("5")));
        assert_eq!(to_infix("1 2 3 + +"), Ok(String::from("1 (2 + 3) +")));
    }

    #[test]
    fn reports_errors_when_converting_postfix() {
        assert_eq!(to_infix("2 +"), Err(RpnError::NotEnoughOperands));
        assert_eq!(to_infix("2 nope +"), Err(RpnError::InvalidToken));
        assert_eq!(to_infix("1 2"), Err(RpnError::ExtraOperands));
        assert_eq!(to_infix(""), Err(RpnError::NotEnoughOperands));
    }
}
