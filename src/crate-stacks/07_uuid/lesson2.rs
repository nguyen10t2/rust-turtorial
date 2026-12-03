//! Lesson 2 — UUID với `serde` và dạng chuẩn.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Item {
    pub id: Uuid,
    pub name: String,
}

/// Bài 2.1: serialize `Item`; UUID tự chuyển thành chuỗi JSON.
pub fn item_to_json(item: &Item) -> String {
    todo!("dùng serde_json::to_string(item).expect(...)")
}

/// Bài 2.2: parse `Item` từ JSON.
pub fn item_from_json(input: &str) -> Result<Item, serde_json::Error> {
    todo!("dùng serde_json::from_str(input)")
}

/// Bài 2.3: trả UUID dạng có dấu gạch nối chuẩn (canonical).
pub fn canonical(id: &Uuid) -> String {
    todo!("dùng id.hyphenated().to_string()")
}

/// Bài 2.4: tạo UUID nil bằng API của crate.
pub fn nil() -> Uuid {
    todo!("dùng Uuid::nil()")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "550e8400-e29b-41d4-a716-446655440000";

    fn item() -> Item {
        Item {
            id: Uuid::parse_str(SAMPLE).unwrap(),
            name: "book".to_string(),
        }
    }

    #[test]
    fn serializes_uuid_as_string() {
        assert_eq!(
            item_to_json(&item()),
            r#"{"id":"550e8400-e29b-41d4-a716-446655440000","name":"book"}"#
        );
    }

    #[test]
    fn deserializes_uuid_from_string() {
        let json = r#"{"id":"550e8400-e29b-41d4-a716-446655440000","name":"book"}"#;
        assert_eq!(item_from_json(json).unwrap(), item());
        assert!(item_from_json(r#"{"id":"bad","name":"book"}"#).is_err());
    }

    #[test]
    fn formats_canonical_and_nil_values() {
        assert_eq!(canonical(&Uuid::parse_str(SAMPLE).unwrap()), SAMPLE);
        assert_eq!(canonical(&nil()), "00000000-0000-0000-0000-000000000000");
        assert!(nil().is_nil());
    }
}
