//! Lesson 3 — `ValueEnum`, `value_parser` và giá trị mặc định.

use std::ffi::OsString;

use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    Fast,
    Safe,
}

#[derive(Debug, Parser, PartialEq, Eq)]
#[command(name = "bench")]
pub struct BenchCli {
    /// Chế độ chạy.
    #[arg(long, value_enum, default_value = "safe")]
    pub mode: Mode,

    /// Port trong khoảng 1..=65535.
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=65535), default_value_t = 8080)]
    pub port: u16,

    /// Host mặc định localhost.
    #[arg(long, default_value = "localhost")]
    pub host: String,
}

/// Bài 3.1: parse `BenchCli`.
pub fn parse_bench<I, T>(args: I) -> Result<BenchCli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    todo!("dùng BenchCli::try_parse_from(args)")
}

/// Bài 3.2: kiểm tra mode có phải `Fast` không.
pub fn is_fast(cli: &BenchCli) -> bool {
    todo!("dùng matches!(cli.mode, Mode::Fast)")
}

/// Bài 3.3: trả địa chỉ dạng `host:port`.
pub fn endpoint(cli: &BenchCli) -> String {
    todo!("dùng format! để ghép host và port")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_defaults() {
        let cli = parse_bench(["bench"]).unwrap();
        assert_eq!(cli.mode, Mode::Safe);
        assert_eq!(cli.port, 8080);
        assert_eq!(cli.host, "localhost");
        assert_eq!(endpoint(&cli), "localhost:8080");
        assert!(!is_fast(&cli));
    }

    #[test]
    fn parses_mode_and_values() {
        let cli = parse_bench([
            "bench", "--mode", "fast", "--port", "3000", "--host", "0.0.0.0",
        ])
        .unwrap();
        assert_eq!(cli.mode, Mode::Fast);
        assert_eq!(cli.port, 3000);
        assert_eq!(cli.host, "0.0.0.0");
        assert!(is_fast(&cli));
        assert_eq!(endpoint(&cli), "0.0.0.0:3000");
    }

    #[test]
    fn rejects_invalid_enum_and_port() {
        assert!(parse_bench(["bench", "--mode", "turbo"]).is_err());
        assert!(parse_bench(["bench", "--port", "0"]).is_err());
        assert!(parse_bench(["bench", "--port", "70000"]).is_err());
        assert!(parse_bench(["bench", "--port", "abc"]).is_err());
    }
}
