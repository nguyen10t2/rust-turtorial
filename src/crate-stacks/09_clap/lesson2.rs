//! Lesson 2 — subcommand với `clap` derive.

use std::ffi::OsString;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser, PartialEq, Eq)]
#[command(name = "todo", about = "quản lý công việc đơn giản")]
pub struct App {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand, PartialEq, Eq)]
pub enum Command {
    /// Thêm công việc mới.
    Add {
        text: String,
        #[arg(short, long, default_value_t = 1)]
        priority: u8,
    },
    /// Liệt kê công việc.
    List {
        #[arg(long)]
        all: bool,
    },
}

/// Bài 2.1: parse `App` gồm một subcommand bắt buộc.
pub fn parse_app<I, T>(args: I) -> Result<App, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    todo!("dùng App::try_parse_from(args)")
}

/// Bài 2.2: trả `true` nếu subcommand là `Add`.
pub fn is_add(app: &App) -> bool {
    todo!("dùng matches!(app.command, Command::Add {{ .. }})")
}

/// Bài 2.3: mô tả subcommand thành chuỗi.
///
/// * `Add { text, priority }` → `add: <text> (priority <priority>)`
/// * `List { all }` → `list: all` hoặc `list: todo`
pub fn describe(app: &App) -> String {
    todo!("match &app.command để tạo chuỗi theo mô tả ở trên")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_add_subcommand() {
        let app = parse_app(["todo", "add", "học clap", "-p", "3"]).unwrap();
        assert_eq!(
            app.command,
            Command::Add {
                text: "học clap".to_string(),
                priority: 3,
            }
        );
        assert!(is_add(&app));
    }

    #[test]
    fn uses_add_defaults() {
        let app = parse_app(["todo", "add", "viết test"]).unwrap();
        assert_eq!(
            app.command,
            Command::Add {
                text: "viết test".to_string(),
                priority: 1,
            }
        );
    }

    #[test]
    fn parses_list_subcommand() {
        let app = parse_app(["todo", "list", "--all"]).unwrap();
        assert_eq!(app.command, Command::List { all: true });
        assert!(!is_add(&app));
    }

    #[test]
    fn requires_a_subcommand() {
        assert!(parse_app(["todo"]).is_err());
        assert!(parse_app(["todo", "unknown"]).is_err());
    }

    #[test]
    fn describes_subcommands() {
        let add = parse_app(["todo", "add", "học clap", "-p", "3"]).unwrap();
        assert_eq!(describe(&add), "add: học clap (priority 3)");

        let all = parse_app(["todo", "list", "--all"]).unwrap();
        assert_eq!(describe(&all), "list: all");

        let todo = parse_app(["todo", "list"]).unwrap();
        assert_eq!(describe(&todo), "list: todo");
    }
}
