//! Lesson 1 — match, tìm tất cả và thay thế.
//!
//! `regex` biên dịch pattern thành automaton một lần; gọi `Regex::new` lặp lại
//! trong vòng lặp sẽ tốn CPU. Trong code thật, hãy compile một lần và tái sử dụng.

use regex::Regex;

/// Bài 1.1: kiểm tra email đơn giản: có `@` và phần sau `@` có dấu chấm.
pub fn is_valid_email(text: &str) -> bool {
    todo!("compile pattern ^[^@\\s]+@[^@\\s]+\\.[^@\\s]+$ rồi dùng is_match(text)")
}

/// Bài 1.2: lấy mọi số nguyên (có thể âm) trong chuỗi.
pub fn extract_numbers(text: &str) -> Vec<i64> {
    todo!("dùng Regex::new(r\"-?\\d+\"), find_iter, parse từng match và collect")
}

/// Bài 1.3: thay mọi chữ số bằng `*`.
pub fn mask_digits(text: &str) -> String {
    todo!("dùng Regex::new(r\"\\d\").replace_all(text, \"*\").to_string()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_simple_emails() {
        assert!(is_valid_email("an@example.com"));
        assert!(is_valid_email("a.b+c@mail.co.uk"));
        assert!(!is_valid_email("an@example"));
        assert!(!is_valid_email("an example@mail.com"));
        assert!(!is_valid_email("an@@mail.com"));
    }

    #[test]
    fn extracts_positive_and_negative_numbers() {
        assert_eq!(extract_numbers("a1 b-2 c33"), vec![1, -2, 33]);
        assert_eq!(extract_numbers("no numbers"), Vec::<i64>::new());
        assert_eq!(extract_numbers("-10--20"), vec![-10, -20]);
    }

    #[test]
    fn masks_every_digit() {
        assert_eq!(mask_digits("a1b22"), "a*b**");
        assert_eq!(mask_digits("no digits"), "no digits");
        assert_eq!(mask_digits("123"), "***");
    }
}
