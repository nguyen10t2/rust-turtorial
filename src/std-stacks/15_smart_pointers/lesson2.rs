//! Lesson 2 — chia sẻ quyền sở hữu với `Rc<T>` và `Weak`.
//!
//! `Rc<T>` đếm số chủ sở hữu trong cùng một luồng. `Rc::clone` chỉ tăng bộ
//! đếm tham chiếu, không sao chép dữ liệu bên trong; `Rc` không an toàn giữa
//! nhiều luồng. `Rc::downgrade` tạo `Weak` không giữ dữ liệu sống, dùng để
//! phá vòng tham chiếu.

use std::rc::{Rc, Weak};

/// Bài 2.1: tạo thêm một chủ sở hữu cho cùng chuỗi.
pub fn clone_shared(text: &Rc<String>) -> Rc<String> {
    todo!("Clone Rc để chia sẻ cùng dữ liệu")
}

/// Bài 2.2: tạo một tham chiếu yếu (không tăng strong count) rồi đọc dữ liệu nếu còn.
///
/// Trả `Some(nội dung)` nếu dữ liệu còn sống, `None` nếu đã bị drop.
pub fn peek_weak(owner: &Rc<String>) -> Option<String> {
    todo!("Rc::downgrade(owner) tạo Weak, rồi upgrade() để thử đọc")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloned_rc_shares_the_same_allocation() {
        let original = Rc::new(String::from("Rust"));
        let shared = clone_shared(&original);

        assert!(Rc::ptr_eq(&original, &shared));
        assert_eq!(Rc::strong_count(&original), 2);
        assert_eq!(shared.as_str(), "Rust");
    }

    #[test]
    fn dropping_one_owner_keeps_the_other_alive() {
        let original = Rc::new(String::from("ownership"));
        let shared = clone_shared(&original);
        drop(shared);

        assert_eq!(Rc::strong_count(&original), 1);
        assert_eq!(original.as_str(), "ownership");
    }

    #[test]
    fn weak_reference_reads_while_owner_is_alive() {
        let owner = Rc::new(String::from("alive"));
        let value = peek_weak(&owner).expect("owner still holds data");
        assert_eq!(value, "alive");
        // Weak không giữ dữ liệu sống: strong count vẫn là 1.
        assert_eq!(Rc::strong_count(&owner), 1);
    }

    #[test]
    fn weak_reference_is_none_after_owner_drops() {
        let owner = Rc::new(String::from("temporary"));
        let weak: Weak<String> = Rc::downgrade(&owner);
        drop(owner);
        assert!(weak.upgrade().is_none());
    }
}
