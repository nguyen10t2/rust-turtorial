//! Lesson 4 — `Args` flatten và quan hệ giữa các tham số.

use std::ffi::OsString;

use clap::{Args, Parser};

#[derive(Debug, Args, PartialEq, Eq)]
pub struct NetworkArgs {
    #[arg(long, default_value = "localhost")]
    pub host: String,

    #[arg(long, default_value_t = 8080)]
    pub port: u16,
}

#[derive(Debug, Args, PartialEq, Eq)]
pub struct AuthArgs {
    #[arg(long, conflicts_with = "token")]
    pub user: Option<String>,

    #[arg(long)]
    pub token: Option<String>,
}

#[derive(Debug, Parser, PartialEq, Eq)]
#[command(name = "server")]
pub struct ServerCli {
    #[command(flatten)]
    pub network: NetworkArgs,

    #[command(flatten)]
    pub auth: AuthArgs,

    #[arg(long)]
    pub debug: bool,
}

/// Bài 4.1: parse `ServerCli` với các nhóm tham số được flatten.
pub fn parse_server<I, T>(args: I) -> Result<ServerCli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    todo!("dùng ServerCli::try_parse_from(args)")
}

/// Bài 4.2: trả endpoint `host:port`.
pub fn endpoint(cli: &ServerCli) -> String {
    todo!("dùng format! để ghép network.host và network.port")
}

/// Bài 4.3: trả `"user"`, `"token"` hoặc `"anonymous"`.
pub fn auth_kind(cli: &ServerCli) -> &'static str {
    todo!(
        "match (&cli.auth.user, &cli.auth.token): có user → user, có token → token, còn lại → anonymous"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattens_defaults() {
        let cli = parse_server(["server"]).unwrap();
        assert_eq!(cli.network.host, "localhost");
        assert_eq!(cli.network.port, 8080);
        assert_eq!(cli.auth.user, None);
        assert_eq!(cli.auth.token, None);
        assert!(!cli.debug);
        assert_eq!(endpoint(&cli), "localhost:8080");
        assert_eq!(auth_kind(&cli), "anonymous");
    }

    #[test]
    fn parses_flattened_groups() {
        let cli = parse_server([
            "server", "--host", "0.0.0.0", "--port", "9000", "--user", "an", "--debug",
        ])
        .unwrap();

        assert_eq!(endpoint(&cli), "0.0.0.0:9000");
        assert_eq!(auth_kind(&cli), "user");
        assert!(cli.debug);
    }

    #[test]
    fn parses_token_auth() {
        let cli = parse_server(["server", "--token", "secret"]).unwrap();
        assert_eq!(auth_kind(&cli), "token");
    }

    #[test]
    fn rejects_conflicting_auth_options() {
        assert!(parse_server(["server", "--user", "an", "--token", "secret"]).is_err());
        assert!(parse_server(["server", "--port", "70000"]).is_err());
    }
}
