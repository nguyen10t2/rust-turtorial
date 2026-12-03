//! Lesson 3 — error lồng nhau, `#[source]`, `#[from]` và `Error::source`.

use std::error::Error;
use std::io;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("io error: {0}")]
    Io(#[from] io::Error),

    #[error("corrupt record at offset {offset}")]
    Corrupt { offset: usize },
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("storage failed")]
    Storage(#[from] StorageError),

    #[error("not found: {0}")]
    NotFound(String),
}

/// Bài 3.1: parse offset; lỗi parse thành `NotFound`, offset 0 là `Corrupt`.
pub fn read_offset(input: &str) -> Result<usize, LoadError> {
    todo!("parse input thành usize, map_err thành NotFound; nếu offset == 0 trả Storage(Corrupt)")
}

/// Bài 3.2: tạo lỗi I/O bọc trong `StorageError`.
pub fn io_failure(message: &str) -> StorageError {
    todo!("dùng StorageError::Io(io::Error::other(message.to_string()))")
}

/// Bài 3.3: trả mô tả lỗi gốc gần nhất dưới dạng chuỗi, nếu có.
pub fn root_cause(error: &(dyn Error + 'static)) -> Option<String> {
    todo!("duyệt error.source() đến khi không còn source, trả source cuối cùng dạng to_string")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_offsets() {
        assert_eq!(read_offset("12").unwrap(), 12);
        assert_eq!(read_offset("1").unwrap(), 1);
    }

    #[test]
    fn builds_nested_errors() {
        assert!(matches!(
            read_offset("0"),
            Err(LoadError::Storage(StorageError::Corrupt { offset: 0 }))
        ));
        assert!(matches!(
            read_offset("abc"),
            Err(LoadError::NotFound(ref value)) if value == "abc"
        ));
    }

    #[test]
    fn exposes_source_chain() {
        let error = read_offset("0").unwrap_err();
        assert_eq!(error.to_string(), "storage failed");
        assert!(error.source().is_some());
        assert!(
            error
                .source()
                .unwrap()
                .downcast_ref::<StorageError>()
                .is_some()
        );
    }

    #[test]
    fn finds_root_cause() {
        let error = read_offset("0").unwrap_err();
        assert_eq!(
            root_cause(&error),
            Some("corrupt record at offset 0".to_string())
        );

        let io_error = io_failure("disk full");
        assert_eq!(io_error.to_string(), "io error: disk full");
        assert_eq!(root_cause(&io_error), Some("disk full".to_string()));
    }
}
