//! Lesson 4 — UUID v5 (deterministic) và các dạng biểu diễn.

use uuid::Uuid;

/// Bài 4.1: tạo UUID v5 trong namespace DNS cho `name`.
///
/// Cùng `name` luôn cho cùng UUID; khác namespace/name cho UUID khác.
pub fn dns_uuid(name: &str) -> Uuid {
    todo!("dùng Uuid::new_v5(&Uuid::NAMESPACE_DNS, name.as_bytes())")
}

/// Bài 4.2: tạo UUID v5 trong namespace URL.
pub fn url_uuid(url: &str) -> Uuid {
    todo!("dùng Uuid::new_v5(&Uuid::NAMESPACE_URL, url.as_bytes())")
}

/// Bài 4.3: trả dạng 32 ký tự hex không dấu gạch nối.
pub fn simple(id: &Uuid) -> String {
    todo!("dùng id.simple().to_string()")
}

/// Bài 4.4: trả dạng URN, bắt đầu bằng `urn:uuid:`.
pub fn urn(id: &Uuid) -> String {
    todo!("dùng id.urn().to_string()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v5_is_deterministic_per_namespace() {
        let first = dns_uuid("example.com");
        let second = dns_uuid("example.com");

        assert_eq!(first, second);
        assert_eq!(first.get_version_num(), 5);
        assert_ne!(dns_uuid("example.com"), dns_uuid("example.org"));
        assert_ne!(
            dns_uuid("example.com"),
            url_uuid("example.com"),
            "namespace phải ảnh hưởng tới kết quả"
        );
    }

    #[test]
    fn url_namespace_is_also_deterministic() {
        assert_eq!(
            url_uuid("https://example.com"),
            url_uuid("https://example.com")
        );
        assert_eq!(url_uuid("https://example.com").get_version_num(), 5);
    }

    #[test]
    fn formats_simple_and_urn() {
        let id = dns_uuid("rust-lang.org");
        let simple = simple(&id);
        assert_eq!(simple.len(), 32);
        assert!(!simple.contains('-'));
        assert!(urn(&id).starts_with("urn:uuid:"));
        assert!(urn(&id).ends_with(&id.to_string()));
    }
}
