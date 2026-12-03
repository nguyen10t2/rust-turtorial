//! Lesson 1 — UUID v4, parse và dạng rút gọn.

use uuid::Uuid;

/// Bài 1.1: tạo UUID phiên bản 4 (ngẫu nhiên).
pub fn new_v4() -> Uuid {
    todo!("dùng Uuid::new_v4()")
}

/// Bài 1.2: parse UUID từ chuỗi; chuỗi sai định dạng trả lỗi.
pub fn parse(input: &str) -> Result<Uuid, uuid::Error> {
    todo!("dùng Uuid::parse_str(input)")
}

/// Bài 1.3: lấy 8 ký tự đầu của UUID dạng hiển thị.
pub fn short(id: &Uuid) -> String {
    todo!("dùng id.to_string(), lấy ..8 và to_string()")
}

/// Bài 1.4: kiểm tra UUID nil (toàn số 0).
pub fn is_nil(id: &Uuid) -> bool {
    todo!("dùng id.is_nil()")
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    const SAMPLE: &str = "550e8400-e29b-41d4-a716-446655440000";

    #[test]
    fn creates_random_v4_uuids() {
        let first = new_v4();
        let second = new_v4();

        assert_eq!(first.get_version_num(), 4);
        assert!(!is_nil(&first));
        assert_ne!(first, second);
    }

    #[test]
    fn parses_canonical_uuid_strings() {
        assert_eq!(parse(SAMPLE).unwrap(), Uuid::parse_str(SAMPLE).unwrap());
        assert!(parse("not-a-uuid").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn shortens_uuid_to_first_eight_chars() {
        assert_eq!(short(&Uuid::parse_str(SAMPLE).unwrap()), "550e8400");
        assert_eq!(short(&Uuid::nil()), "00000000");
    }

    #[test]
    fn detects_nil_uuid() {
        assert!(is_nil(&Uuid::nil()));
        assert!(!is_nil(&Uuid::parse_str(SAMPLE).unwrap()));
    }
}
