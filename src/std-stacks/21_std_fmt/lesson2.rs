//! Lesson 2 — `write!`, `writeln!` và trait `std::fmt::Write`.
//!
//! `write!` ghi vào bất kỳ `impl fmt::Write`; `String` và `Formatter` đều hỗ trợ.
//! Khác với `format!`, cách này tránh tạo nhiều chuỗi trung gian khi ghép dần.

use std::fmt::Write;

/// Bài 2.1: ghép các dòng `tên` căn trái 8 ký tự và `điểm` căn phải 4 ký tự.
///
/// Mỗi dòng kết thúc bằng `\n`; danh sách rỗng cho chuỗi rỗng.
pub fn render_rows(rows: &[(&str, i32)]) -> String {
    todo!("tạo String, dùng writeln! để ghi từng dòng: tên căn trái 8, điểm căn phải 4")
}

/// Bài 2.2: biểu diễn hai chuỗi kèm dấu ngoặc kép bằng `Debug`.
///
/// Việc dùng `{:?}` giúp chuỗi có dấu cách hoặc ký tự đặc biệt vẫn rõ ràng.
pub fn debug_pair(left: &str, right: &str) -> String {
    todo!("dùng format! với left/right ở dạng Debug và đặt trong ngoặc tròn")
}

/// Bài 2.3: trả về chuỗi `Debug` của `text`, tức là được bọc trong `"` và escape.
pub fn quoted(text: &str) -> String {
    todo!("dùng format! để lấy biểu diễn Debug của text (tự thêm ngoặc kép)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_aligned_rows() {
        assert_eq!(render_rows(&[]), "");
        let rendered = render_rows(&[("an", 7), ("binh", 12)]);
        assert_eq!(rendered, "an         7\nbinh      12\n");
        assert_eq!(rendered.lines().count(), 2);
    }

    #[test]
    fn debugs_pairs_with_quotes() {
        assert_eq!(debug_pair("an", "binh"), "(\"an\", \"binh\")");
        assert_eq!(debug_pair("", "a b"), "(\"\", \"a b\")");
    }

    #[test]
    fn quotes_and_escapes_text() {
        assert_eq!(quoted("rust"), "\"rust\"");
        assert_eq!(quoted("a\nb"), "\"a\\nb\"");
        assert_eq!(quoted("\""), "\"\\\"\"");
    }
}
