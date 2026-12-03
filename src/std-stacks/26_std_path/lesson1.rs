//! Lesson 1 — `Path`, `PathBuf`, stem, extension và `join`.

use std::path::{Path, PathBuf};

/// Bài 1.1: trả `(stem, extension)` của tên file; thiếu một trong hai thì `None`.
///
/// Ví dụ `archive.tar.gz` → `("archive.tar", "gz")`.
pub fn stem_and_ext(path: &Path) -> Option<(String, String)> {
    todo!(
        "lấy path.file_stem()? và path.extension()?, chuyển cả hai bằng to_string_lossy().into_owned()"
    )
}

/// Bài 1.2: nối `base` với từng phần tử trong `parts`.
pub fn join_parts(base: &Path, parts: &[&str]) -> PathBuf {
    todo!("bắt đầu từ base.to_path_buf(), fold từng part bằng path.push(part) hoặc .join(part)")
}

/// Bài 1.3: đổi phần mở rộng của đường dẫn.
pub fn change_extension(path: &Path, extension: &str) -> PathBuf {
    todo!("dùng PathBuf::from(path).with_extension(extension)")
}

/// Bài 1.4: trả tên file cuối cùng dưới dạng `String`, nếu có.
pub fn file_name(path: &Path) -> Option<String> {
    todo!("dùng path.file_name()?.to_str().map(str::to_string)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_stem_and_extension() {
        assert_eq!(
            stem_and_ext(Path::new("archive.tar.gz")),
            Some(("archive.tar".to_string(), "gz".to_string()))
        );
        assert_eq!(
            stem_and_ext(Path::new("report.pdf")),
            Some(("report".to_string(), "pdf".to_string()))
        );
        assert_eq!(stem_and_ext(Path::new("README")), None);
        assert_eq!(stem_and_ext(Path::new(".gitignore")), None);
    }

    #[test]
    fn joins_multiple_parts() {
        let expected = Path::new("root").join("a").join("b").join("c.txt");
        assert_eq!(
            join_parts(Path::new("root"), &["a", "b", "c.txt"]),
            expected
        );
        assert_eq!(join_parts(Path::new("root"), &[]), PathBuf::from("root"));
    }

    #[test]
    fn changes_and_reads_extensions() {
        assert_eq!(
            change_extension(Path::new("notes.txt"), "md"),
            PathBuf::from("notes.md")
        );
        assert_eq!(
            change_extension(Path::new("notes"), "md"),
            PathBuf::from("notes.md")
        );
        assert_eq!(file_name(Path::new("a/b/c.txt")), Some("c.txt".to_string()));
        assert_eq!(file_name(Path::new("..")), None);
    }
}
