//! Lesson 4 — Tìm kiếm và chia string slice.

/// Bài 4.1: trả về phần đuôi file (sau dấu `.` cuối cùng), mượn slice từ `path`.
/// Không có dấu chấm trả `None`; dấu chấm ở cuối trả `Some("")`.
pub fn file_extension(path: &str) -> Option<&str> {
    todo!("dùng path.rsplit_once('.') và trả Some(đuôi), không có dấu chấm thì None")
}

/// Bài 4.2: tìm vị trí byte đầu tiên của `needle` trong `haystack`.
/// Trả `None` nếu không tìm thấy; kết quả là chỉ số byte, không phải chỉ số ký tự.
pub fn find_substring(haystack: &str, needle: &str) -> Option<usize> {
    todo!("dùng haystack.find(needle) để nhận Option chỉ số byte")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_file_extension() {
        assert_eq!(file_extension("report.pdf"), Some("pdf"));
        assert_eq!(file_extension("archive.tar.gz"), Some("gz"));
        assert_eq!(file_extension("README"), None);
        assert_eq!(file_extension("notes."), Some(""));
    }

    #[test]
    fn finds_substring_byte_index() {
        assert_eq!(find_substring("hello rust", "rust"), Some(6));
        assert_eq!(find_substring("hello", "z"), None);
        assert_eq!(find_substring("chào bạn", "bạn"), Some(6));
    }
}