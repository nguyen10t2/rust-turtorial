//! Lesson 1 — Tạo và sửa `String`.
//!
//! `String` sở hữu dữ liệu UTF-8 có thể thay đổi; string literal có kiểu `&'static str`.

/// Bài 1.1: trả lời `Xin chào, <name>!` dưới dạng `String` mới.
pub fn greeting(name: &str) -> String {
    todo!("dùng format! để ghép Xin chào, tên và dấu ! thành String")
}

/// Bài 1.2: nối hậu tố vào chuỗi mutable được mượn.
pub fn append_suffix(text: &mut String, suffix: &str) {
    todo!("gọi text.push_str(suffix) để nối hậu tố vào chuỗi mutable")
}

/// Bài 1.3: lặp `word` đúng `times` lần thành một `String`.
/// `times == 0` trả chuỗi rỗng.
pub fn repeat_word(word: &str, times: usize) -> String {
    todo!("dùng word.repeat(times)")
}

/// Bài 1.4: bọc `text` trong cặp thẻ, ví dụ bọc "hi" bằng "b" cho `<b>hi</b>`.
pub fn wrap_in_tag(text: &str, tag: &str) -> String {
    todo!("dùng format! để ghép dấu <, tag, dấu >, text, rồi thẻ đóng </tag>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_owned_greeting() {
        assert_eq!(greeting("Rust"), "Xin chào, Rust!");
        assert_eq!(greeting(""), "Xin chào, !");
    }

    #[test]
    fn mutates_string_by_appending_suffix() {
        let mut text = String::from("Rust");
        append_suffix(&mut text, "!");
        assert_eq!(text, "Rust!");
    }

    #[test]
    fn repeats_word_n_times() {
        assert_eq!(repeat_word("ab", 3), "ababab");
        assert_eq!(repeat_word("x", 0), "");
    }

    #[test]
    fn wraps_text_in_tag() {
        assert_eq!(wrap_in_tag("hi", "b"), "<b>hi</b>");
        assert_eq!(wrap_in_tag("", "p"), "<p></p>");
    }
}