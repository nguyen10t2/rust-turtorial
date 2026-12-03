//! Lesson 3 — `RegexBuilder`, split, replace và vị trí match.

use regex::{Regex, RegexBuilder};

/// Bài 3.1: kiểm tra `haystack` có chứa `needle` không, không phân biệt hoa thường.
pub fn contains_ci(haystack: &str, needle: &str) -> bool {
    todo!("dùng RegexBuilder với regex::escape(needle), case_insensitive(true), build, is_match")
}

/// Bài 3.2: tách chuỗi theo dấu phẩy, bỏ khoảng trắng quanh mỗi phần.
pub fn split_csv(text: &str) -> Vec<&str> {
    todo!("dùng Regex::new(r\"\\s*,\\s*\").split(text).collect()")
}

/// Bài 3.3: thay mọi cụm chữ số bằng `[number]`.
pub fn redact_numbers(text: &str) -> String {
    todo!("dùng Regex::new(r\"\\d+\").replace_all(text, \"[number]\").to_string()")
}

/// Bài 3.4: trả vị trí byte `(start, end)` của match đầu tiên.
pub fn first_span(text: &str, pattern: &str) -> Option<(usize, usize)> {
    todo!("Regex::new(pattern).ok()?.find(text).map(|m| (m.start(), m.end()))")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn searches_case_insensitively_with_escaped_needle() {
        assert!(contains_ci("Hello Rust", "rust"));
        assert!(contains_ci("a.b", "A.B"));
        assert!(!contains_ci("a.b", "axb"));
        assert!(!contains_ci("hello", "xyz"));
    }

    #[test]
    fn splits_and_trims_csv_fields() {
        assert_eq!(split_csv("a, b ,c"), vec!["a", "b", "c"]);
        assert_eq!(split_csv("only"), vec!["only"]);
        assert_eq!(split_csv(""), vec![""]);
    }

    #[test]
    fn redacts_all_numbers() {
        assert_eq!(redact_numbers("call 123 now"), "call [number] now");
        assert_eq!(redact_numbers("1 and 22"), "[number] and [number]");
        assert_eq!(redact_numbers("no digits"), "no digits");
    }

    #[test]
    fn reports_first_match_span() {
        assert_eq!(first_span("hello world", "world"), Some((6, 11)));
        assert_eq!(first_span("abc123", r"\d+"), Some((3, 6)));
        assert_eq!(first_span("abc", r"\d+"), None);
        assert_eq!(first_span("abc", "("), None);
    }
}
