//! Lesson 4 — `RegexSet`, capture lặp và escape pattern.

use regex::{Regex, RegexSet};

/// Bài 4.1: trả chỉ số các pattern trong set khớp với `text`.
///
/// Set được cố định theo thứ tự: `error`, `warn`, `info`.
pub fn matched_rules(text: &str) -> Vec<usize> {
    todo!("RegexSet::new([\"error\", \"warn\", \"info\"]).unwrap().matches(text).iter().collect()")
}

/// Bài 4.2: lấy các cặp `key=value` dạng chữ/số bằng `captures_iter`.
pub fn key_values(text: &str) -> Vec<(String, String)> {
    todo!("Regex::new(r\"(?P<key>\\w+)=(?P<value>\\w+)\") rồi captures_iter, lấy group key/value")
}

/// Bài 4.3: escape ký tự đặc biệt để dùng chuỗi như pattern literal.
pub fn literal_pattern(text: &str) -> String {
    todo!("dùng regex::escape(text)")
}

/// Bài 4.4: thay lần xuất hiện đầu tiên của pattern bằng replacement.
pub fn replace_first(text: &str, pattern: &str, replacement: &str) -> String {
    todo!("Regex::new(pattern).unwrap().replacen(text, 1, replacement).to_string()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_multiple_patterns_at_once() {
        assert_eq!(matched_rules("warn: error occurred"), vec![0, 1]);
        assert_eq!(matched_rules("info only"), vec![2]);
        assert!(matched_rules("nothing").is_empty());
    }

    #[test]
    fn extracts_repeated_key_value_pairs() {
        assert_eq!(
            key_values("a=1 b=two c=3"),
            vec![
                ("a".to_string(), "1".to_string()),
                ("b".to_string(), "two".to_string()),
                ("c".to_string(), "3".to_string()),
            ]
        );
        assert!(key_values("no pairs").is_empty());
    }

    #[test]
    fn escapes_literal_patterns() {
        let pattern = literal_pattern("a.b*c");
        let regex = Regex::new(&pattern).unwrap();
        assert!(regex.is_match("a.b*c"));
        assert!(!regex.is_match("axbcc"));
        assert_eq!(pattern, r"a\.b\*c");
    }

    #[test]
    fn replaces_only_first_match() {
        assert_eq!(replace_first("a a a", "a", "b"), "b a a");
        assert_eq!(replace_first("abc", "z", "x"), "abc");
    }
}
