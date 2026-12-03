//! Lesson 2 — components, đường dẫn tương đối và tên thư mục cha.

use std::path::{Path, PathBuf};

/// Bài 2.1: trả tên thư mục cha gần nhất, ví dụ `a/b/c.txt` → `Some("b")`.
pub fn parent_dir_name(path: &Path) -> Option<String> {
    todo!("dùng path.parent()?.file_name()?.to_str().map(str::to_string)")
}

/// Bài 2.2: coi tên file bắt đầu bằng `.` là file ẩn.
pub fn is_hidden(path: &Path) -> bool {
    todo!("lấy path.file_name(), chuyển lossy và kiểm tra starts_with('.')")
}

/// Bài 2.3: đếm số component của đường dẫn (bao gồm `RootDir` hoặc `CurDir` nếu có).
pub fn component_count(path: &Path) -> usize {
    todo!("dùng path.components().count()")
}

/// Bài 2.4: nếu `child` là đường dẫn tuyệt đối thì giữ nguyên, ngược lại nối vào `base`.
pub fn resolve(base: &Path, child: &Path) -> PathBuf {
    todo!("nếu child.is_absolute() trả child.to_path_buf(), ngược lại trả base.join(child)")
}

/// Bài 2.5: trả đường dẫn không có phần mở rộng, dạng `PathBuf`.
pub fn without_extension(path: &Path) -> PathBuf {
    todo!("dùng PathBuf::from(path).with_extension(\"\")")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_parent_directory_name() {
        assert_eq!(
            parent_dir_name(Path::new("a/b/c.txt")),
            Some("b".to_string())
        );
        assert_eq!(parent_dir_name(Path::new("a/b")), Some("a".to_string()));
        assert_eq!(parent_dir_name(Path::new("file.txt")), None);
    }

    #[test]
    fn detects_hidden_files() {
        assert!(is_hidden(Path::new(".env")));
        assert!(is_hidden(Path::new("dir/.gitignore")));
        assert!(!is_hidden(Path::new("dir/file.txt")));
        assert!(!is_hidden(Path::new(".")));
    }

    #[test]
    fn counts_components() {
        assert_eq!(component_count(Path::new("a/b/c")), 3);
        assert_eq!(component_count(Path::new("./a")), 2);
        assert_eq!(component_count(Path::new("/a")), 2);
    }

    #[test]
    fn resolves_absolute_and_relative_children() {
        let absolute = if cfg!(windows) {
            PathBuf::from("C:\\tmp\\x")
        } else {
            PathBuf::from("/tmp/x")
        };
        assert_eq!(resolve(Path::new("base"), &absolute), absolute);
        assert_eq!(
            resolve(Path::new("base"), Path::new("child")),
            Path::new("base").join("child")
        );
    }

    #[test]
    fn removes_extension() {
        assert_eq!(
            without_extension(Path::new("notes.txt")),
            PathBuf::from("notes")
        );
        assert_eq!(
            without_extension(Path::new("archive.tar.gz")),
            PathBuf::from("archive.tar")
        );
        assert_eq!(
            without_extension(Path::new("README")),
            PathBuf::from("README")
        );
    }
}
