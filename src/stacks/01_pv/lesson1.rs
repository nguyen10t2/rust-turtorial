//! Lesson 1 — Số nguyên (`i8`…`i128`, `u8`…`u128`, `isize`, `usize`).
//!
//! `i32` là kiểu nguyên có dấu thường dùng; chọn kiểu theo miền giá trị cần lưu.
//! Lưu ý phép toán số nguyên có thể overflow trong build debug; dùng `checked_add`,
//! `saturating_add`, `wrapping_add` hoặc ép kiểu `as` khi cần kiểm soát.

/// Bài 1.1: kiểm tra `value` thuộc đoạn đóng `[min, max]`; giả sử `min <= max`.
/// Ví dụ: `is_in_range(5, 1, 5) == true`.
pub fn is_in_range(value: i32, min: i32, max: i32) -> bool {
    todo!("so sánh value lớn hơn hoặc bằng min và nhỏ hơn hoặc bằng max")
}

/// Bài 1.2: phân loại số nguyên thành `negative`, `zero`, `positive`.
pub fn classify_integer(value: i32) -> &'static str {
    todo!("dùng match: 0 trả zero, giá trị âm trả negative, còn lại positive")
}

/// Bài 1.3: cộng hai số nhưng phát hiện overflow thay vì để panic.
/// Trả `None` nếu kết quả vượt miền `i32`, ngược lại `Some(tổng)`.
pub fn safe_add(left: i32, right: i32) -> Option<i32> {
    todo!("dùng left.checked_add(right) để nhận Option<i32>")
}

/// Bài 1.4: đưa giá trị `i64` bất kỳ về miền `u8` theo kiểu saturating.
/// Giá trị âm thành 0, trên 255 thành 255, còn lại giữ nguyên.
pub fn clamp_to_u8(value: i64) -> u8 {
    todo!("kẹp value vào đoạn 0..=255 rồi ép kiểu `as u8`; có thể dùng clamp(0, 255)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_inclusive_range() {
        assert!(is_in_range(5, 1, 5));
        assert!(is_in_range(1, 1, 5));
        assert!(!is_in_range(0, 1, 5));
        assert!(!is_in_range(6, 1, 5));
    }

    #[test]
    fn classifies_signed_integers() {
        assert_eq!(classify_integer(-1), "negative");
        assert_eq!(classify_integer(0), "zero");
        assert_eq!(classify_integer(7), "positive");
    }

    #[test]
    fn detects_overflow_on_addition() {
        assert_eq!(safe_add(2, 3), Some(5));
        assert_eq!(safe_add(i32::MAX, 1), None);
        assert_eq!(safe_add(i32::MIN, -1), None);
    }

    #[test]
    fn saturates_into_u8_range() {
        assert_eq!(clamp_to_u8(-5), 0);
        assert_eq!(clamp_to_u8(42), 42);
        assert_eq!(clamp_to_u8(1000), 255);
    }
}