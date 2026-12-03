//! Lesson 2 — named capture groups, replace và tách từ.

use regex::Regex;

#[derive(Debug, PartialEq, Eq)]
pub struct DateParts {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// Bài 2.1: parse ngày dạng `YYYY-MM-DD` bằng named capture groups.
pub fn parse_date(text: &str) -> Option<DateParts> {
    todo!(
        "compile pattern với named groups year, month, day (mỗi nhóm là 4/2/2 chữ số); captures(text)?; parse từng group"
    )
}

/// Bài 2.2: gộp mọi khoảng trắng liên tiếp thành một dấu cách và trim hai đầu.
pub fn collapse_spaces(text: &str) -> String {
    todo!("dùng Regex::new(r\"\\s+\").replace_all(text.trim(), \" \").to_string()")
}

/// Bài 2.3: đổi `key=value` thành `key: value` nhưng giữ nguyên nếu thiếu dấu `=`.
pub fn normalize_assignment(text: &str) -> String {
    todo!(
        "compile pattern ^([A-Za-z_][A-Za-z0-9_]*)=(.*)$; nếu captures thì ghép lại bằng $1: $2, ngược lại trả nguyên chuỗi"
    )
}

/// Bài 2.4: tách các từ chỉ gồm chữ cái ASCII.
pub fn ascii_words(text: &str) -> Vec<String> {
    todo!("dùng Regex::new(r\"[A-Za-z]+\") và find_iter, map as_str().to_string()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_named_date_groups() {
        assert_eq!(
            parse_date("2026-12-03"),
            Some(DateParts {
                year: 2026,
                month: 12,
                day: 3
            })
        );
        assert_eq!(parse_date("03/12/2026"), None);
        assert_eq!(parse_date("2026-12"), None);
    }

    #[test]
    fn collapses_whitespace() {
        assert_eq!(collapse_spaces("  rust   is\tfast\n"), "rust is fast");
        assert_eq!(collapse_spaces(""), "");
    }

    #[test]
    fn normalizes_assignments() {
        assert_eq!(normalize_assignment("port=8080"), "port: 8080");
        assert_eq!(normalize_assignment("name = an"), "name = an");
        assert_eq!(normalize_assignment("just-text"), "just-text");
        assert_eq!(normalize_assignment("a="), "a: ");
    }

    #[test]
    fn extracts_ascii_words() {
        assert_eq!(
            ascii_words("Rust 2026: fast & safe"),
            vec!["Rust", "fast", "safe"]
        );
        assert!(ascii_words("123 !!!").is_empty());
    }
}
