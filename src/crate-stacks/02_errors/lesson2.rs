//! Lesson 2 — `anyhow` cho ứng dụng và lan truyền lỗi có context.
//!
//! `anyhow::Result<T>` giấu kiểu lỗi cụ thể, phù hợp với `main`, CLI và code ứng
//! dụng nơi chỉ cần log hoặc hiển thị lỗi. Dùng `.context(...)` để thêm ngữ cảnh
//! khi lỗi đi qua nhiều bước.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};

/// Bài 2.1: parse chuỗi dạng `"1,2"` thành cặp số nguyên.
///
/// Thiếu dấu phẩy trả lỗi; lỗi parse phải có context `"invalid left"` hoặc
/// `"invalid right"` để người dùng biết bên nào sai.
pub fn parse_pair(input: &str) -> Result<(i32, i32)> {
    todo!(
        "dùng split_once(',').ok_or_else(|| anyhow!(...))?; parse từng bên với .context(\"invalid left/right\")?"
    )
}

/// Bài 2.2: đọc file và trả độ dài nội dung, thêm context chứa đường dẫn.
pub fn file_len(path: &Path) -> Result<usize> {
    todo!(
        "dùng fs::read_to_string(path).with_context(|| format! với đường dẫn path.display())? rồi trả .len()"
    )
}

/// Bài 2.3: yêu cầu số dương, nếu không thì trả lỗi bằng `bail!`.
pub fn require_positive(value: i32) -> Result<i32> {
    todo!("nếu value <= 0 thì bail! với thông báo value must be positive; ngược lại Ok(value)")
}

/// Bài 2.4: dùng `anyhow!` để tạo lỗi trực tiếp khi thiếu tên.
pub fn greet(name: Option<&str>) -> Result<String> {
    todo!("dùng name.ok_or_else(|| anyhow!(\"missing name\"))? rồi trả Ok với chuỗi hello và name")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "rust_crate_errors_{}_{}_{}",
            std::process::id(),
            tag,
            nanos
        ))
    }

    #[test]
    fn parses_pairs_with_context() {
        assert_eq!(parse_pair("1,2").unwrap(), (1, 2));
        assert_eq!(parse_pair("-3, 4").unwrap(), (-3, 4));

        let missing_comma = parse_pair("12").unwrap_err().to_string();
        assert!(missing_comma.contains("comma"));

        let bad_left = format!("{:#}", parse_pair("x,2").unwrap_err());
        assert!(bad_left.contains("invalid left"));

        let bad_right = format!("{:#}", parse_pair("1,x").unwrap_err());
        assert!(bad_right.contains("invalid right"));
    }

    #[test]
    fn reads_files_with_path_context() {
        let path = temp_path("file");
        fs::write(&path, "hello").unwrap();
        assert_eq!(file_len(&path).unwrap(), 5);
        fs::remove_file(&path).unwrap();

        let error = format!("{:#}", file_len(&path).unwrap_err());
        assert!(error.contains("failed to read"));
        assert!(error.contains(&path.display().to_string()));
    }

    #[test]
    fn validates_positive_values() {
        assert_eq!(require_positive(3).unwrap(), 3);
        assert!(
            require_positive(0)
                .unwrap_err()
                .to_string()
                .contains("positive")
        );
        assert!(require_positive(-1).is_err());
    }

    #[test]
    fn requires_name_for_greeting() {
        assert_eq!(greet(Some("an")).unwrap(), "hello an");
        assert!(
            greet(None)
                .unwrap_err()
                .to_string()
                .contains("missing name")
        );
    }
}
