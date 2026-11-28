//! Lesson 1 — Tìm kiếm dòng trong nội dung văn bản (bài tập kiểu mini-grep).
//!
//! Trả về các dòng mượn từ input để tránh cấp phát lại từng dòng.

/// Bài 1.1: trả các dòng có chứa `query`, giữ nguyên thứ tự và phân biệt hoa thường.
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    todo!("Duyệt lines và giữ lại dòng có chứa query")
}

/// Bài 1.2: như `search` nhưng không phân biệt hoa thường.
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    todo!("Chuẩn hóa query/dòng hoặc dùng contains_ignore_ascii_case")
}

/// Bài 1.3: trả về dòng đầu tiên khớp cùng chỉ số của nó (bắt đầu từ 0).
///
/// Không có dòng khớp thì trả `None`. Kết hợp `enumerate` với tìm kiếm.
pub fn first_match_index<'a>(query: &str, contents: &'a str) -> Option<(usize, &'a str)> {
    todo!("Dùng lines().enumerate(), tìm dòng đầu chứa query rồi trả Some((i, line))")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "Rust is fast\nTrust me\nI like RUST\nGo is fun";

    #[test]
    fn searches_matching_lines_in_order() {
        assert_eq!(search("Rust", TEXT), vec!["Rust is fast"]);
        assert_eq!(search("rust", TEXT), vec!["I like RUST"]);
        assert!(search("missing", TEXT).is_empty());
    }

    #[test]
    fn supports_case_insensitive_search() {
        assert_eq!(
            search_case_insensitive("rust", TEXT),
            vec!["Rust is fast", "I like RUST"]
        );
        assert!(search_case_insensitive("missing", TEXT).is_empty());
        assert_eq!(search_case_insensitive("", TEXT).len(), 4);
    }

    #[test]
    fn finds_index_of_first_matching_line() {
        assert_eq!(first_match_index("fast", TEXT), Some((0, "Rust is fast")));
        assert_eq!(first_match_index("RUST", TEXT), Some((2, "I like RUST")));
        assert_eq!(first_match_index("missing", TEXT), None);
    }
}
