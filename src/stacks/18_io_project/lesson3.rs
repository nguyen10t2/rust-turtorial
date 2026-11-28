//! Lesson 3 — Đọc config từ environment và chọn chế độ chạy.
//!
//! Bài tập không đọc environment trực tiếp để test ổn định; truyền giá trị flag vào.

/// Bài 3.1: xác định chế độ tìm kiếm từ giá trị environment.
/// Chỉ chuỗi `"1"` hoặc `"true"` (không phân biệt hoa thường) bật chế độ.
pub fn ignore_case(value: Option<&str>) -> bool {
    todo!("Xử lý Option và parse boolean theo mô tả")
}

/// Bài 3.2: trả lỗi nếu query rỗng hoặc chỉ gồm whitespace; ngược lại trả query đã trim.
pub fn validate_query(query: &str) -> Result<String, &'static str> {
    todo!("Trim query và trả lỗi phù hợp nếu rỗng")
}

/// Bài 3.3: gộp flag và query thành một mô tả chế độ chạy.
///
/// Trả `Some("case-insensitive: <query>")` khi bật phân biệt hoa thường, ngược lại
/// `Some("case-sensitive: <query>")`; query không hợp lệ trả `None`.
pub fn describe_search(value: Option<&str>, query: &str) -> Option<String> {
    todo!(
        "Dùng ignore_case(value) và validate_query(query); nếu query hợp lệ thì \
         format chuỗi theo chế độ, ngược lại trả None"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_case_flag_without_process_environment() {
        assert!(ignore_case(Some("1")));
        assert!(ignore_case(Some("TRUE")));
        assert!(ignore_case(Some("true")));
        assert!(!ignore_case(Some("0")));
        assert!(!ignore_case(Some("yes")));
        assert!(!ignore_case(None));
    }

    #[test]
    fn validates_and_normalizes_query() {
        assert_eq!(validate_query("  rust "), Ok(String::from("rust")));
        assert_eq!(validate_query("  "), Err("query must not be empty"));
        assert_eq!(validate_query(""), Err("query must not be empty"));
    }

    #[test]
    fn describes_search_mode_or_fails_on_bad_query() {
        assert_eq!(
            describe_search(Some("1"), " rust "),
            Some(String::from("case-insensitive: rust"))
        );
        assert_eq!(
            describe_search(None, "rust"),
            Some(String::from("case-sensitive: rust"))
        );
        assert_eq!(describe_search(Some("1"), "   "), None);
    }
}
