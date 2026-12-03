//! Lesson 3 — UUID v7, số 128-bit và byte conversion.

use uuid::Uuid;

/// Bài 3.1: tạo UUID v7 (time-ordered).
pub fn now_v7() -> Uuid {
    todo!("dùng Uuid::now_v7()")
}

/// Bài 3.2: tạo UUID từ số 128-bit.
pub fn from_u128(value: u128) -> Uuid {
    todo!("dùng Uuid::from_u128(value)")
}

/// Bài 3.3: đổi UUID thành số 128-bit.
pub fn to_u128(id: &Uuid) -> u128 {
    todo!("dùng id.as_u128()")
}

/// Bài 3.4: chuyển UUID sang mảng 16 byte rồi tạo lại UUID từ mảng đó.
pub fn byte_roundtrip(id: &Uuid) -> Uuid {
    todo!("dùng Uuid::from_bytes(*id.as_bytes())")
}

/// Bài 3.5: trả số phiên bản (4, 5, 7, ...).
pub fn version(id: &Uuid) -> usize {
    todo!("dùng id.get_version_num()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_time_ordered_v7() {
        let id = now_v7();
        assert_eq!(version(&id), 7);
        assert!(!id.is_nil());
    }

    #[test]
    fn converts_to_and_from_u128() {
        let value = 0x1234_5678_9abc_def0_1122_3344_5566_7788u128;
        let id = from_u128(value);
        assert_eq!(to_u128(&id), value);
        assert_eq!(id, Uuid::from_u128(value));
    }

    #[test]
    fn roundtrips_through_bytes() {
        let id = from_u128(42);
        assert_eq!(byte_roundtrip(&id), id);
        assert_eq!(id.as_bytes().len(), 16);
    }

    #[test]
    fn reports_versions() {
        assert_eq!(version(&Uuid::new_v4()), 4);
        assert_eq!(version(&now_v7()), 7);
    }
}
