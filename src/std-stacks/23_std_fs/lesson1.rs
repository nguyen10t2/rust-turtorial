//! Lesson 1 — `fs::write`, `fs::read_to_string` và `fs::read_dir`.

use std::fs;
use std::io;
use std::path::Path;

/// Bài 1.1: ghi `text` vào `path` rồi đọc lại nội dung.
pub fn save_and_load(path: &Path, text: &str) -> io::Result<String> {
    todo!("dùng fs::write(path, text)? rồi trả fs::read_to_string(path)")
}

/// Bài 1.2: tạo thư mục và các file rỗng, sau đó trả tên file đã sắp xếp.
pub fn create_and_list(dir: &Path, names: &[&str]) -> io::Result<Vec<String>> {
    todo!(
        "dùng fs::create_dir_all(dir)?; với mỗi tên dùng fs::write(dir.join(name), [])?; đọc fs::read_dir, lấy file_name().to_string_lossy() rồi sort"
    )
}

/// Bài 1.3: kiểm tra một đường dẫn có tồn tại và là file hay không.
pub fn is_file(path: &Path) -> bool {
    todo!("dùng path.is_file()")
}

/// Bài 1.4: nối nội dung hai file vào một file mới.
pub fn concat_files(left: &Path, right: &Path, output: &Path) -> io::Result<()> {
    todo!(
        "đọc hai file bằng fs::read_to_string, ghép bằng format! hoặc push_str, rồi fs::write vào output"
    )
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
            "rust_std_fs_{}_{}_{}",
            std::process::id(),
            tag,
            nanos
        ))
    }

    #[test]
    fn saves_and_loads_text() {
        let dir = temp_path("save");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("note.txt");

        assert_eq!(save_and_load(&path, "xin chào").unwrap(), "xin chào");
        assert!(is_file(&path));
        assert_eq!(fs::read_to_string(&path).unwrap(), "xin chào");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn creates_files_and_lists_sorted_names() {
        let dir = temp_path("list");
        let names = create_and_list(&dir, &["b.txt", "a.txt", "c.txt"]).unwrap();

        assert_eq!(names, vec!["a.txt", "b.txt", "c.txt"]);
        assert!(is_file(&dir.join("a.txt")));
        assert!(!is_file(&dir.join("missing.txt")));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn concatenates_two_files() {
        let dir = temp_path("concat");
        fs::create_dir_all(&dir).unwrap();
        let left = dir.join("left.txt");
        let right = dir.join("right.txt");
        let output = dir.join("out.txt");
        fs::write(&left, "foo").unwrap();
        fs::write(&right, "bar").unwrap();

        concat_files(&left, &right, &output).unwrap();
        assert_eq!(fs::read_to_string(&output).unwrap(), "foobar");

        fs::remove_dir_all(&dir).unwrap();
    }
}
