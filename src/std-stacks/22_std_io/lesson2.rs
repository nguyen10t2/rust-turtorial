//! Lesson 2 — `Write`, `ErrorKind` và tạo lỗi I/O.

use std::io::{self, ErrorKind, Write};

/// Bài 2.1: ghi từng dòng kèm `\n` vào một `Vec<u8>`.
pub fn write_lines(lines: &[&str]) -> io::Result<Vec<u8>> {
    todo!("tạo Vec<u8>, dùng writeln! để ghi từng dòng kèm xuống dòng rồi trả Ok(buffer)")
}

/// Bài 2.2: nối các mẩu byte bằng `write_all`.
pub fn write_raw(parts: &[&[u8]]) -> io::Result<Vec<u8>> {
    todo!("tạo Vec<u8>, gọi buffer.write_all(part)? cho từng part rồi trả Ok(buffer)")
}

/// Bài 2.3: mô tả ngắn gọn một lỗi I/O dựa trên `ErrorKind`.
///
/// `NotFound` → `"not found"`, `PermissionDenied` → `"permission denied"`,
/// các loại khác → `"other"`.
pub fn describe_error(error: &io::Error) -> &'static str {
    todo!("match error.kind() với ErrorKind::NotFound, PermissionDenied và nhánh _")
}

/// Bài 2.4: tạo lỗi `InvalidData` với thông điệp cho trước.
pub fn invalid_data(message: &str) -> io::Error {
    todo!("io::Error::new(ErrorKind::InvalidData, message.to_string())")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_lines_with_newlines() {
        assert_eq!(write_lines(&["a", "b"]).unwrap(), b"a\nb\n");
        assert_eq!(write_lines(&[]).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn concatenates_raw_parts() {
        assert_eq!(write_raw(&[b"ru", b"st"]).unwrap(), b"rust");
        assert_eq!(write_raw(&[]).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn describes_error_kinds() {
        assert_eq!(
            describe_error(&io::Error::from(ErrorKind::NotFound)),
            "not found"
        );
        assert_eq!(
            describe_error(&io::Error::from(ErrorKind::PermissionDenied)),
            "permission denied"
        );
        assert_eq!(describe_error(&invalid_data("bad")), "other");
    }

    #[test]
    fn creates_invalid_data_errors() {
        let error = invalid_data("sai định dạng");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert_eq!(error.to_string(), "sai định dạng");
    }
}
