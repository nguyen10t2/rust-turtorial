//! Lesson 5 — `Default`.
//!
//! Implement Default thủ công khi giá trị mặc định có ý nghĩa nghiệp vụ thay vì
//! các giá trị zero/empty tự sinh; kết hợp với struct-update `..Default::default()`.

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub retries: u8,
    pub verbose: bool,
    pub username: String,
    pub timeout_ms: u32,
}

impl Default for Config {
    /// Bài 5.1: mặc định retries=3, verbose=false, username="guest", timeout_ms=1000.
    fn default() -> Self {
        todo!("trả Config {{ retries: 3, verbose: false, username: \"guest\", timeout_ms: 1000 }}")
    }
}

/// Bài 5.2: tạo Config chỉ đổi username, các trường khác dùng mặc định.
pub fn config_for(username: &str) -> Config {
    todo!("Config {{ username: username.to_string(), ..Config::default() }}")
}

/// Bài 5.3: bật chế độ verbose, giữ nguyên các trường mặc định còn lại.
pub fn verbose_config() -> Config {
    todo!("Config {{ verbose: true, ..Config::default() }}")
}

/// Bài 5.4: tăng số lần retry thêm `extra`, xuất phát từ mặc định.
pub fn config_with_retries(extra: u8) -> Config {
    todo!("lấy Config::default() rồi cộng retries với extra (dùng wrapping_add để không panic)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_documented_defaults() {
        assert_eq!(
            Config::default(),
            Config {
                retries: 3,
                verbose: false,
                username: String::from("guest"),
                timeout_ms: 1000,
            }
        );
    }

    #[test]
    fn overrides_only_username() {
        let config = config_for("nguyen");
        assert_eq!(config.username, "nguyen");
        assert_eq!(config.retries, 3);
        assert!(!config.verbose);
        assert_eq!(config.timeout_ms, 1000);
    }

    #[test]
    fn toggles_verbose_only() {
        let config = verbose_config();
        assert!(config.verbose);
        assert_eq!(config.username, "guest");
        assert_eq!(config.retries, 3);
    }

    #[test]
    fn bumps_retry_count() {
        assert_eq!(config_with_retries(0).retries, 3);
        assert_eq!(config_with_retries(2).retries, 5);
    }
}
