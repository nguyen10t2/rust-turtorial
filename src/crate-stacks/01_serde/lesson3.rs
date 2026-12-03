//! Lesson 3 — attribute `serde`: rename, skip, default và flatten.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ServerConfig {
    pub host_name: String,
    pub port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExtendedConfig {
    #[serde(flatten)]
    pub server: ServerConfig,
    pub workers: usize,
}

/// Bài 3.1: serialize `ServerConfig` theo tên field camelCase.
pub fn config_to_json(config: &ServerConfig) -> String {
    todo!("dùng serde_json::to_string(config).expect(...)")
}

/// Bài 3.2: parse config; field `tls` thiếu thì thành `None`.
pub fn config_from_json(input: &str) -> Result<ServerConfig, serde_json::Error> {
    todo!("dùng serde_json::from_str(input)")
}

/// Bài 3.3: serialize config mở rộng; các field của server được flatten.
pub fn extended_to_json(config: &ExtendedConfig) -> String {
    todo!("dùng serde_json::to_string(config).expect(...)")
}

/// Bài 3.4: lấy `hostName` từ JSON mà không cần deserialize toàn bộ struct.
pub fn host_from_json(input: &str) -> Option<String> {
    todo!("parse thành Value rồi dùng value.get(\"hostName\")?.as_str().map(str::to_string)")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ServerConfig {
        ServerConfig {
            host_name: "localhost".to_string(),
            port: 8080,
            tls: None,
        }
    }

    #[test]
    fn renames_fields_and_skips_none() {
        assert_eq!(
            config_to_json(&config()),
            r#"{"hostName":"localhost","port":8080}"#
        );

        let with_tls = ServerConfig {
            tls: Some(true),
            ..config()
        };
        assert_eq!(
            config_to_json(&with_tls),
            r#"{"hostName":"localhost","port":8080,"tls":true}"#
        );
    }

    #[test]
    fn defaults_missing_tls_to_none() {
        let parsed = config_from_json(r#"{"hostName":"example.com","port":443}"#).unwrap();
        assert_eq!(
            parsed,
            ServerConfig {
                host_name: "example.com".to_string(),
                port: 443,
                tls: None,
            }
        );
    }

    #[test]
    fn flattens_nested_struct() {
        let extended = ExtendedConfig {
            server: config(),
            workers: 4,
        };
        let value: Value = serde_json::from_str(&extended_to_json(&extended)).unwrap();
        assert_eq!(value["hostName"], "localhost");
        assert_eq!(value["port"], 8080);
        assert_eq!(value["workers"], 4);
        assert!(value.get("server").is_none());
    }

    #[test]
    fn reads_one_field_from_json() {
        assert_eq!(
            host_from_json(r#"{"hostName":"an.dev","port":80}"#),
            Some("an.dev".to_string())
        );
        assert_eq!(host_from_json(r#"{"hostName":1}"#), None);
        assert_eq!(host_from_json("not json"), None);
    }
}
