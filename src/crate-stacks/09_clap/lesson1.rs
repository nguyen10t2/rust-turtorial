//! Lesson 1 — derive `Parser`, flag, option và positional arguments.
//!
//! `clap` sinh phần `--help`, kiểm tra kiểu và thông báo lỗi tự động. Dùng
//! `try_parse_from` trong test để không phụ thuộc vào `std::env::args`.

use std::ffi::OsString;

use clap::Parser;

#[derive(Debug, Parser, PartialEq, Eq)]
#[command(name = "demo", version, about = "CLI mẫu cho bài học clap")]
pub struct Cli {
    /// Bật log chi tiết.
    #[arg(short, long)]
    pub verbose: bool,

    /// Số lần chạy.
    #[arg(short, long, default_value_t = 1)]
    pub count: u8,

    /// Các file cần xử lý.
    #[arg(value_name = "FILE")]
    pub files: Vec<String>,
}

/// Bài 1.1: parse `Cli` từ một iterator tham số.
pub fn parse_cli<I, T>(args: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    todo!("dùng Cli::try_parse_from(args)")
}

/// Bài 1.2: trả `true` nếu có ít nhất một file.
pub fn has_files(cli: &Cli) -> bool {
    todo!("dùng !cli.files.is_empty()")
}

/// Bài 1.3: mô tả CLI thành chuỗi, ví dụ `verbose=true, count=2, files=2`.
pub fn describe(cli: &Cli) -> String {
    todo!("dùng format! để ghép verbose, count và số lượng files")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flags_options_and_files() {
        let cli = parse_cli(["demo", "-v", "-c", "3", "a.txt", "b.txt"]).unwrap();
        assert_eq!(
            cli,
            Cli {
                verbose: true,
                count: 3,
                files: vec!["a.txt".to_string(), "b.txt".to_string()],
            }
        );
    }

    #[test]
    fn uses_default_values() {
        let cli = parse_cli(["demo"]).unwrap();
        assert!(!cli.verbose);
        assert_eq!(cli.count, 1);
        assert!(cli.files.is_empty());
        assert!(!has_files(&cli));
    }

    #[test]
    fn rejects_unknown_flags_and_bad_values() {
        assert!(parse_cli(["demo", "--unknown"]).is_err());
        assert!(parse_cli(["demo", "--count", "999"]).is_err());
    }

    #[test]
    fn describes_parsed_cli() {
        let cli = parse_cli(["demo", "--verbose", "--count", "2", "x", "y"]).unwrap();
        assert!(has_files(&cli));
        assert_eq!(describe(&cli), "verbose=true, count=2, files=2");
    }
}
