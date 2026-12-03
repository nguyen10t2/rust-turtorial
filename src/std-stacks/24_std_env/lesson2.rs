//! Lesson 2 — phân tích tham số dòng lệnh từ một iterator `String`.
//!
//! Tách phần parse khỏi `env::args()` giúp test dễ và tái sử dụng được. Phần tử
//! đầu tiên của `args` là tên chương trình và bị bỏ qua.

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub verbose: bool,
    pub name: Option<String>,
    pub files: Vec<String>,
}

/// Bài 2.1: parse các tham số dạng:
///
/// * `--verbose` bật cờ `verbose`;
/// * `--name <value>` lấy giá trị kế tiếp, thiếu giá trị là lỗi;
/// * các tham số còn lại được thêm vào `files`.
pub fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    todo!(
        "bỏ phần tử đầu bằng iter.next(); duyệt phần còn lại: \"--verbose\" bật cờ, \"--name\" lấy iter.next() hoặc trả Err, còn lại push vào files"
    )
}

/// Bài 2.2: trả tên chương trình (phần tử đầu) hoặc `"unknown"` nếu rỗng.
pub fn program_name(args: &[String]) -> &str {
    todo!("dùng args.first().map(String::as_str).unwrap_or(\"unknown\")")
}

/// Bài 2.3: trả các tham số không bắt đầu bằng `-`.
pub fn positional(args: &[String]) -> Vec<&str> {
    todo!("duyệt args, giữ lại các phần tử không bắt đầu bằng '-' dưới dạng &str")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parses_flags_names_and_files() {
        let parsed = parse_args(args(&[
            "tool",
            "--verbose",
            "--name",
            "an",
            "a.txt",
            "b.txt",
        ]))
        .unwrap();

        assert_eq!(
            parsed,
            Options {
                verbose: true,
                name: Some("an".to_string()),
                files: vec!["a.txt".to_string(), "b.txt".to_string()],
            }
        );
    }

    #[test]
    fn uses_defaults_for_empty_arguments() {
        assert_eq!(parse_args(args(&["tool"])).unwrap(), Options::default());
        assert_eq!(
            parse_args(Vec::<String>::new()).unwrap(),
            Options::default()
        );
    }

    #[test]
    fn rejects_name_without_value() {
        assert!(parse_args(args(&["tool", "--name"])).is_err());
        assert!(parse_args(args(&["tool", "--verbose", "--name"])).is_err());
    }

    #[test]
    fn extracts_program_name_and_positionals() {
        let input = args(&["tool", "-v", "a.txt", "--name", "an"]);
        assert_eq!(program_name(&input), "tool");
        assert_eq!(program_name(&[]), "unknown");
        assert_eq!(positional(&input), vec!["tool", "a.txt", "an"]);
    }
}
