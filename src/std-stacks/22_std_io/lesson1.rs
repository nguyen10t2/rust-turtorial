//! Lesson 1 — `Read`, `BufRead` và `Cursor`.
//!
//! Các trait trong `std::io` cho phép cùng một hàm làm việc với file, mạng hoặc
//! buffer trong bộ nhớ. `Cursor<&[u8]>` là nguồn dữ liệu tiện cho bài tập và test.

use std::io::{self, BufRead, BufReader, Cursor, Read};

/// Bài 1.1: đọc toàn bộ byte từ một slice trong bộ nhớ.
pub fn read_all(bytes: &[u8]) -> io::Result<Vec<u8>> {
    todo!("tạo Cursor::new(bytes), gọi Read::read_to_end vào một Vec rồi trả kết quả")
}

/// Bài 1.2: đọc toàn bộ slice thành `String` (lỗi nếu không phải UTF-8 hợp lệ).
pub fn read_string(bytes: &[u8]) -> io::Result<String> {
    todo!("tạo Cursor::new(bytes) rồi dùng Read::read_to_string")
}

/// Bài 1.3: trả các dòng khác rỗng (sau khi `trim`) từ một chuỗi.
///
/// Dùng `BufReader` + `.lines()`; mỗi dòng trả về đã bỏ ký tự xuống dòng.
pub fn non_empty_lines(text: &str) -> io::Result<Vec<String>> {
    todo!(
        "bọc Cursor::new(text) trong BufReader, duyệt .lines(), lấy từng dòng bằng ?, bỏ dòng mà trim() rỗng"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_all_bytes_from_cursor() {
        assert_eq!(read_all(b"rust").unwrap(), b"rust");
        assert_eq!(read_all(b"").unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn reads_utf8_strings() {
        assert_eq!(read_string("chào".as_bytes()).unwrap(), "chào");
        assert_eq!(read_string(b"").unwrap(), "");
        assert!(read_string(&[0xff]).is_err());
    }

    #[test]
    fn keeps_only_non_empty_lines() {
        let lines = non_empty_lines("một\n\n  \n hai \nba\n").unwrap();
        assert_eq!(lines, vec!["một", " hai ", "ba"]);
        assert!(non_empty_lines("").unwrap().is_empty());
    }
}
