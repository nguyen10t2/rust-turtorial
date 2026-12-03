//! Lesson 1 — đọc biến môi trường và thông tin tiến trình.
//!
//! `std::env::var` trả `Result` vì biến có thể không tồn tại hoặc không phải
//! UTF-8. Trong bài này ta không sửa biến môi trường (ở edition 2024, `set_var`
//! là `unsafe` vì ảnh hưởng tới các thread khác).

use std::env;

/// Bài 1.1: trả giá trị biến môi trường hoặc `default` nếu không có.
pub fn env_or(key: &str, default: &str) -> String {
    todo!("dùng env::var(key).unwrap_or_else(|_| default.to_string())")
}

/// Bài 1.2: đọc biến môi trường dạng số; thiếu hoặc sai định dạng thì dùng `default`.
pub fn env_u32(key: &str, default: u32) -> u32 {
    todo!("dùng env::var(key).ok().and_then(|value| value.parse().ok()).unwrap_or(default)")
}

/// Bài 1.3: coi các giá trị `1`, `true`, `yes` (không phân biệt hoa thường) là bật.
pub fn env_flag(key: &str) -> bool {
    todo!(
        "lấy env::var(key), chuyển chữ thường và so khớp \"1\" | \"true\" | \"yes\"; mặc định false"
    )
}

/// Bài 1.4: đường dẫn tới file thực thi hiện tại, nếu hệ điều hành cung cấp.
pub fn current_exe() -> Option<std::path::PathBuf> {
    todo!("dùng env::current_exe().ok()")
}

#[cfg(test)]
mod tests {
    use super::*;

    const MISSING: &str = "RUST_STD_LESSONS_MISSING_VARIABLE_123456";

    #[test]
    fn falls_back_when_variable_is_missing() {
        assert_eq!(env_or(MISSING, "mặc định"), "mặc định");
        assert_eq!(env_u32(MISSING, 42), 42);
        assert!(!env_flag(MISSING));
    }

    #[test]
    fn parses_existing_env_values() {
        // `PATH` luôn tồn tại khi chạy test nhưng không phải số, nên dùng default.
        assert_eq!(
            env_u32("PATH", 7),
            7,
            "PATH không phải số nên phải rơi về default"
        );
    }

    #[test]
    fn finds_current_executable() {
        let exe = current_exe().expect("tiến trình test phải có đường dẫn thực thi");
        assert!(exe.exists());
    }
}
