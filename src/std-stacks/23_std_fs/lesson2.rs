//! Lesson 2 — metadata, copy, append và xoá file.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Bài 2.1: trả kích thước file tính bằng byte.
pub fn file_size(path: &Path) -> io::Result<u64> {
    todo!("dùng fs::metadata(path)?.len()")
}

/// Bài 2.2: sao chép `src` sang `dst` rồi trả kích thước bản sao.
pub fn copy_and_size(src: &Path, dst: &Path) -> io::Result<u64> {
    todo!("dùng fs::copy(src, dst)?; giá trị trả về chính là số byte đã copy")
}

/// Bài 2.3: ghi thêm một dòng (kèm `\n`) vào cuối file, tạo file nếu chưa có.
pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    todo!(
        "mở OpenOptions::new().create(true).append(true).open(path)? rồi dùng writeln! ghi thêm dòng"
    )
}

/// Bài 2.4: xoá file nếu tồn tại; không báo lỗi khi file đã biến mất.
pub fn remove_if_exists(path: &Path) -> io::Result<()> {
    todo!("nếu path.exists() thì fs::remove_file(path), ngược lại trả Ok(())")
}

/// Bài 2.5: tạo thư mục rỗng mới; trả `AlreadyExists` nếu đã có.
pub fn create_fresh_dir(path: &Path) -> io::Result<()> {
    todo!("dùng fs::create_dir(path) — khác create_dir_all ở chỗ không bỏ qua thư mục đã tồn tại")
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
            "rust_std_fs2_{}_{}_{}",
            std::process::id(),
            tag,
            nanos
        ))
    }

    #[test]
    fn reports_file_size_and_copies() {
        let dir = temp_path("copy");
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("src.txt");
        let dst = dir.join("dst.txt");
        fs::write(&src, "hello").unwrap();

        assert_eq!(file_size(&src).unwrap(), 5);
        assert_eq!(copy_and_size(&src, &dst).unwrap(), 5);
        assert_eq!(fs::read_to_string(&dst).unwrap(), "hello");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn appends_lines_and_removes_files() {
        let dir = temp_path("append");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("log.txt");

        append_line(&path, "một").unwrap();
        append_line(&path, "hai").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "một\nhai\n");

        remove_if_exists(&path).unwrap();
        remove_if_exists(&path).unwrap();
        assert!(!path.exists());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn creates_directory_only_once() {
        let dir = temp_path("fresh");

        assert!(create_fresh_dir(&dir).is_ok());
        let error = create_fresh_dir(&dir).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);

        fs::remove_dir_all(&dir).unwrap();
    }
}
