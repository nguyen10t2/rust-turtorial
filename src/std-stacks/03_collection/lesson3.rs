//! Lesson 3 — `char`.
//!
//! `char` là một Unicode scalar value, khác `u8` byte và khác grapheme cluster.
//! Ví dụ một emoji ghép có thể gồm nhiều `char`.

/// Bài 3.1: đọc các ký tự chữ số trong `text` thành một số `u32`.
/// Trả `None` nếu có ký tự không phải chữ số hoặc kết quả tràn `u32`; chuỗi rỗng cho 0.
pub fn digits_to_number(text: &str) -> Option<u32> {
    todo!("mỗi ký tự dùng to_digit(10); nếu None trả None, còn lại cộng dồn theo hệ 10 (checked)")
}

/// Bài 3.2: trả về các ký tự ASCII chữ thường.
pub fn lowercase_ascii_letters(text: &str) -> Vec<char> {
    todo!("lọc các ký tự is_ascii_lowercase từ text.chars() rồi collect thành Vec")
}

/// Bài 3.3: đổi chữ hoa thành chữ thường và ngược lại cho các chữ cái ASCII,
/// các ký tự khác giữ nguyên.
pub fn swap_case_ascii(text: &str) -> String {
    todo!("duyệt chars: chữ hoa to_ascii_lowercase, chữ thường to_ascii_uppercase, rồi collect")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_digits_into_number() {
        assert_eq!(digits_to_number("123"), Some(123));
        assert_eq!(digits_to_number("0"), Some(0));
        assert_eq!(digits_to_number(""), Some(0));
        assert_eq!(digits_to_number("12a"), None);
    }

    #[test]
    fn filters_ascii_lowercase_letters() {
        assert_eq!(lowercase_ascii_letters("aB 1z-É"), vec!['a', 'z']);
    }

    #[test]
    fn swaps_ascii_case() {
        assert_eq!(swap_case_ascii("Rust42"), "rUST42");
        assert_eq!(swap_case_ascii(""), "");
        assert_eq!(swap_case_ascii("Éà"), "Éà");
    }
}