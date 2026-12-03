//! Lesson 1 — derive `Serialize`/`Deserialize` và JSON cơ bản.
//!
//! `serde` là crate nền tảng nhất của Rust: gần như mọi thư viện web, database,
//! config đều dùng nó. `serde_json` là định dạng dễ thấy nhất để luyện tập.

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct User {
    pub id: u64,
    pub name: String,
    /// Thiếu trường này trong JSON thì dùng `false`.
    #[serde(default)]
    pub active: bool,
}

/// Bài 1.1: serialize `User` thành chuỗi JSON.
pub fn to_json(user: &User) -> String {
    todo!(
        "dùng serde_json::to_string(user).expect(...) — serialize struct không lỗi với kiểu đơn giản"
    )
}

/// Bài 1.2: parse `User` từ JSON; trả lỗi `serde_json::Error` nếu sai.
pub fn from_json(input: &str) -> Result<User, serde_json::Error> {
    todo!("dùng serde_json::from_str(input)")
}

/// Bài 1.3: trả tên của user nếu JSON hợp lệ, ngược lại `None`.
pub fn name_from_json(input: &str) -> Option<String> {
    todo!("dùng from_json(input).ok() rồi lấy .name")
}

/// Bài 1.4: serialize danh sách user thành JSON array.
pub fn users_to_json(users: &[User]) -> String {
    todo!("dùng serde_json::to_string(users).expect(...)")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn an() -> User {
        User {
            id: 1,
            name: "an".to_string(),
            active: true,
        }
    }

    #[test]
    fn serializes_user_to_json() {
        assert_eq!(to_json(&an()), r#"{"id":1,"name":"an","active":true}"#);
    }

    #[test]
    fn deserializes_user_from_json() {
        let user = from_json(r#"{"id":2,"name":"binh","active":false}"#).unwrap();
        assert_eq!(
            user,
            User {
                id: 2,
                name: "binh".to_string(),
                active: false,
            }
        );
    }

    #[test]
    fn uses_default_for_missing_active_field() {
        let user = from_json(r#"{"id":3,"name":"chi"}"#).unwrap();
        assert!(!user.active);
        assert_eq!(user.name, "chi");
        assert_eq!(
            name_from_json(r#"{"id":4,"name":"dung"}"#),
            Some("dung".to_string())
        );
        assert_eq!(name_from_json("không phải json"), None);
    }

    #[test]
    fn serializes_lists() {
        assert_eq!(
            users_to_json(&[an()]),
            r#"[{"id":1,"name":"an","active":true}]"#
        );
        assert_eq!(users_to_json(&[]), "[]");
    }
}
