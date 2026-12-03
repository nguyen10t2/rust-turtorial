//! Lesson 3 — Tuple struct, unit struct, struct-update `..`, trường riêng và Copy.
//!
//! Tuple struct tạo kiểu từ trường không tên (`Cents(500)`); unit struct là kiểu
//! không có dữ liệu (`Frozen`). Cú pháp `..base` tạo bản sao giữ lại các trường
//! cũ. Trường không `pub` là riêng — chỉ đọc/ghi qua phương thức. Kiểu `Copy`
//! được sao chép thay vì move, nên bản gốc vẫn dùng được sau khi gán.

/// Tuple struct, có Copy: số xu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cents(pub i64);

/// Unit struct: đánh dấu "đã khóa", không mang dữ liệu.
#[derive(Debug, PartialEq, Eq)]
pub struct Locked;

/// Struct có MỘT trường riêng `secret`, dùng `..` để tạo bản biến thể.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    pub label: String,
    pub tier: u8,
    secret: bool,
}

/// Bài 3.1: tổng hai lượng xu.
///
/// Vì `Cents` là `Copy`, cả `a` lẫn `b` vẫn dùng được sau lệnh gọi này.
pub fn total(a: Cents, b: Cents) -> Cents {
    todo!("trả Cents(a.0 + b.0)")
}

/// Bài 3.2: tạo badge mới có nhãn/tier cho trước, `secret` mặc định là `false`.
pub fn new_badge(label: &str, tier: u8) -> Badge {
    todo!("trả Badge {{ label: label.to_string(), tier, secret: false }}")
}

impl Badge {
    /// Bài 3.3: đọc trường riêng `secret` (accessor).
    pub fn is_secret(&self) -> bool {
        todo!("trả self.secret")
    }

    /// Bài 3.4: tạo bản sao chỉ đổi `tier`, giữ nguyên label và secret bằng `..self`.
    pub fn promoted(&self, tier: u8) -> Badge {
        todo!("trả Badge {{ tier, ..self.clone() }} (hoặc dựng thủ công và copy secret)")
    }

    /// Bài 3.5: bật cờ secret tại chỗ.
    pub fn mark_secret(&mut self) {
        todo!("đặt self.secret = true")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_adds_and_originals_still_usable() {
        let a = Cents(250);
        let b = Cents(125);
        assert_eq!(total(a, b), Cents(375));
        assert_eq!(a, Cents(250), "Cents là Copy nên a còn nguyên");
        assert_eq!(b, Cents(125));
        assert_eq!(total(Cents(-5), Cents(5)), Cents(0));
    }

    #[test]
    fn new_badge_defaults_to_not_secret() {
        let badge = new_badge("Top", 3);
        assert_eq!(badge.label, "Top");
        assert_eq!(badge.tier, 3);
        assert!(!badge.is_secret());
    }

    #[test]
    fn promoted_keeps_other_fields_via_struct_update() {
        let mut base = new_badge("Beta", 1);
        base.mark_secret();
        assert!(base.is_secret());

        let up = base.promoted(5);
        assert_eq!(up.tier, 5);
        assert_eq!(up.label, "Beta");
        assert!(up.is_secret(), "secret phải được giữ lại qua ..self");
        assert_eq!(base.tier, 1, "bản gốc không đổi");
    }

    #[test]
    fn unit_struct_supports_equality() {
        assert_eq!(Locked, Locked);
    }
}