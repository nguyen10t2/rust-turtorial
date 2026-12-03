//! Lesson 2 — enum tagging, `serde_json::Value` và macro `json!`.
//!
//! Trong API thực tế, enum thường được gắn tag (`type`) để client biết biến thể
//! nào đang được gửi. `serde_json::Value` hữu ích khi schema chưa cố định.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Login { user: String },
    Logout,
}

/// Bài 2.1: serialize `Event` với tag nội bộ `type`.
pub fn event_to_json(event: &Event) -> String {
    todo!("dùng serde_json::to_string(event).expect(...)")
}

/// Bài 2.2: parse `Event` từ JSON.
pub fn event_from_json(input: &str) -> Result<Event, serde_json::Error> {
    todo!("dùng serde_json::from_str(input)")
}

/// Bài 2.3: tạo JSON object gồm `name` và `score`, dùng macro `json!`.
pub fn score_json(name: &str, score: u32) -> Value {
    todo!("dùng json! với cặp name/score (tên biến và key trùng nhau)")
}

/// Bài 2.4: lấy trường `name` dạng chuỗi từ một `Value`.
pub fn name_of(value: &Value) -> Option<&str> {
    todo!("dùng value.get(\"name\")?.as_str()")
}

/// Bài 2.5: đọc `items` là mảng số, trả tổng; thiếu/sai kiểu trả `None`.
pub fn sum_items(value: &Value) -> Option<i64> {
    todo!("lấy value.get(\"items\")?.as_array()?, duyệt từng phần tử .as_i64()?, cộng dồn")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_events_with_internal_tag() {
        let login = Event::Login {
            user: "an".to_string(),
        };
        assert_eq!(event_to_json(&login), r#"{"type":"login","user":"an"}"#);
        assert_eq!(event_to_json(&Event::Logout), r#"{"type":"logout"}"#);
    }

    #[test]
    fn deserializes_tagged_events() {
        assert_eq!(
            event_from_json(r#"{"type":"login","user":"binh"}"#).unwrap(),
            Event::Login {
                user: "binh".to_string()
            }
        );
        assert_eq!(
            event_from_json(r#"{"type":"logout"}"#).unwrap(),
            Event::Logout
        );
        assert!(event_from_json(r#"{"type":"unknown"}"#).is_err());
    }

    #[test]
    fn builds_json_with_macro() {
        assert_eq!(score_json("an", 9), json!({ "name": "an", "score": 9 }));
        assert_eq!(score_json("an", 9)["score"], json!(9));
    }

    #[test]
    fn reads_fields_from_value() {
        let value = json!({ "name": "chi", "items": [1, 2, 3] });
        assert_eq!(name_of(&value), Some("chi"));
        assert_eq!(name_of(&json!({ "name": 1 })), None);
        assert_eq!(sum_items(&value), Some(6));
        assert_eq!(sum_items(&json!({ "items": [1, "x"] })), None);
        assert_eq!(sum_items(&json!({})), None);
    }
}
