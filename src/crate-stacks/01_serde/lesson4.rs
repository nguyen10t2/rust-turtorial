//! Lesson 4 — byte API, JSON Pointer và làm việc với `Value`.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub version: u32,
    pub tags: Vec<String>,
}

/// Bài 4.1: deserialize từ `&[u8]` (ví dụ dữ liệu đọc từ file/socket).
pub fn parse_package(bytes: &[u8]) -> Result<Package, serde_json::Error> {
    todo!("dùng serde_json::from_slice(bytes)")
}

/// Bài 4.2: serialize thành `Vec<u8>` để ghi ra file/socket.
pub fn package_bytes(package: &Package) -> Result<Vec<u8>, serde_json::Error> {
    todo!("dùng serde_json::to_vec(package)")
}

/// Bài 4.3: đọc giá trị theo JSON Pointer, ví dụ `/tags/1` hoặc `/name`.
///
/// Trả `None` nếu đường dẫn không tồn tại.
pub fn at_path<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    todo!("dùng value.pointer(path)")
}

/// Bài 4.4: chuyển `Value` thành struct `T`.
pub fn from_value<T: DeserializeOwned>(value: Value) -> Result<T, serde_json::Error> {
    todo!("dùng serde_json::from_value(value)")
}

/// Bài 4.5: liệt kê key của một JSON object; không phải object trả Vec rỗng.
pub fn object_keys(value: &Value) -> Vec<String> {
    todo!("dùng value.as_object(), map keys, cloned, collect")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn package() -> Package {
        Package {
            name: "serde".to_string(),
            version: 1,
            tags: vec!["json".to_string(), "derive".to_string()],
        }
    }

    #[test]
    fn parses_and_writes_bytes() {
        let bytes = br#"{"name":"serde","version":1,"tags":["json","derive"]}"#;
        assert_eq!(parse_package(bytes).unwrap(), package());
        assert_eq!(package_bytes(&package()).unwrap(), bytes.to_vec());
        assert!(parse_package(b"{oops").is_err());
    }

    #[test]
    fn follows_json_pointer_paths() {
        let value = json!({
            "name": "an",
            "tags": ["rust", "json"],
            "nested": { "ok": true }
        });
        assert_eq!(at_path(&value, "/name"), Some(&json!("an")));
        assert_eq!(at_path(&value, "/tags/1"), Some(&json!("json")));
        assert_eq!(at_path(&value, "/nested/ok"), Some(&json!(true)));
        assert_eq!(at_path(&value, "/missing"), None);
        assert_eq!(at_path(&value, "/tags/9"), None);
    }

    #[test]
    fn converts_between_value_and_struct() {
        let value = json!({
            "name": "serde",
            "version": 1,
            "tags": ["json", "derive"]
        });
        assert_eq!(from_value::<Package>(value.clone()).unwrap(), package());
        assert!(from_value::<Package>(json!({ "name": "x" })).is_err());
    }

    #[test]
    fn lists_object_keys() {
        let keys = object_keys(&json!({ "b": 1, "a": 2 }));
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&"a".to_string()));
        assert!(keys.contains(&"b".to_string()));
        assert!(object_keys(&json!([1, 2])).is_empty());
    }
}
