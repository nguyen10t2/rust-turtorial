//! Lesson 2 — Parse arguments thành cấu hình và kiểm tra tính hợp lệ.
//!
//! Tách parsing ra hàm thuần để có thể test mà không cần truy cập process arguments.

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub query: String,
    pub filename: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingQuery,
    MissingFilename,
    TooManyArguments,
}

/// Bài 2.1: nhận đúng hai đối số theo thứ tự query, filename.
pub fn parse_args(args: &[String]) -> Result<Config, ConfigError> {
    todo!("Kiểm tra số đối số rồi tạo Config")
}

/// Bài 2.2: chỉ nhận query khi nó khác rỗng sau khi trim.
///
/// Tách bước kiểm tra query khỏi bước parse để tái sử dụng; query rỗng là lỗi.
pub fn parse_query(args: &[String]) -> Result<String, ConfigError> {
    todo!("Lấy phần tử đầu làm query; nếu thiếu hoặc rỗng sau trim trả MissingQuery")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| String::from(*value)).collect()
    }

    #[test]
    fn parses_query_and_filename() {
        assert_eq!(
            parse_args(&args(&["rust", "notes.txt"])),
            Ok(Config {
                query: String::from("rust"),
                filename: String::from("notes.txt"),
            })
        );
    }

    #[test]
    fn reports_argument_errors() {
        assert_eq!(parse_args(&args(&[])), Err(ConfigError::MissingQuery));
        assert_eq!(
            parse_args(&args(&["rust"])),
            Err(ConfigError::MissingFilename)
        );
        assert_eq!(
            parse_args(&args(&["rust", "a.txt", "extra"])),
            Err(ConfigError::TooManyArguments)
        );
    }

    #[test]
    fn rejects_empty_or_missing_query() {
        assert_eq!(
            parse_query(&args(&["  ", "file.txt"])),
            Err(ConfigError::MissingQuery)
        );
        assert_eq!(parse_query(&args(&[])), Err(ConfigError::MissingQuery));
        assert_eq!(
            parse_query(&args(&["rust", "file.txt"])),
            Ok(String::from("rust"))
        );
    }
}
