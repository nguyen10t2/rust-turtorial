//! Lesson 2 — UTF-8, `char` và string slice.
//!
//! `String` được lưu UTF-8 nên không index trực tiếp theo vị trí ký tự. `char` là
//! một Unicode scalar value; nó vẫn không đại diện đầy đủ cho grapheme/emoji ghép.

/// Bài 2.1: trả về tối đa `max_chars` Unicode scalar values đầu tiên.
/// Không được panic khi giới hạn vượt độ dài hoặc nằm giữa byte của ký tự UTF-8.
pub fn take_chars(text: &str, max_chars: usize) -> String {
    todo!("duyệt text.chars(), take(max_chars) rồi collect thành String")
}

/// Bài 2.2: đếm số Unicode scalar values trong string slice.
pub fn char_count(text: &str) -> usize {
    todo!("đếm số ký tự bằng text.chars().count()")
}

/// Bài 2.3: trả về `(số byte, số Unicode scalar values)` của chuỗi.
/// Cho thấy hai độ dài này khác nhau khi chuỗi có ký tự nhiều byte.
pub fn byte_and_char_len(text: &str) -> (usize, usize) {
    todo!("số byte bằng text.len(), số ký tự bằng text.chars().count()")
}

/// Bài 2.4: trả về ký tự thứ `index` (theo ký tự, không phải byte).
/// Trả `None` nếu `index` vượt số ký tự; không được panic.
pub fn nth_char(text: &str, index: usize) -> Option<char> {
    todo!("duyệt text.chars() rồi dùng .nth(index) để lấy ký tự thứ index")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_unicode_characters_safely() {
        assert_eq!(take_chars("chào bạn", 4), "chào");
        assert_eq!(take_chars("a🙂b", 2), "a🙂");
        assert_eq!(take_chars("abc", 0), "");
        assert_eq!(take_chars("abc", 10), "abc");
    }

    #[test]
    fn counts_unicode_scalar_values() {
        assert_eq!(char_count("Rust"), 4);
        assert_eq!(char_count("a🙂b"), 3);
        assert_eq!(char_count(""), 0);
    }

    #[test]
    fn distinguishes_bytes_and_chars() {
        assert_eq!(byte_and_char_len("Rust"), (4, 4));
        assert_eq!(byte_and_char_len("à"), (2, 1));
        assert_eq!(byte_and_char_len("🙂"), (4, 1));
    }

    #[test]
    fn reads_nth_char_without_panic() {
        assert_eq!(nth_char("chào", 2), Some('à'));
        assert_eq!(nth_char("chào", 10), None);
        assert_eq!(nth_char("", 0), None);
    }
}