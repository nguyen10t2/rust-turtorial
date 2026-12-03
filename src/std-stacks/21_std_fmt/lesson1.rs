//! Lesson 1 — `Display`, `Debug` và macro `format!`.

use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct Fraction {
    pub numerator: i64,
    pub denominator: i64,
}

impl fmt::Display for Fraction {
    /// Bài 1.1: in phân số dưới dạng `tử/mẫu`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("dùng write! trên f để in tử và mẫu cách nhau dấu /")
    }
}

/// Bài 1.2: biểu diễn một byte dạng hex hai chữ số, ví dụ `0x0f`.
pub fn hex_dump(byte: u8) -> String {
    todo!("dùng format! với tiền tố 0x và byte ở dạng hex 2 chữ số")
}

/// Bài 1.3: căn trái chuỗi trong đúng `width` ký tự.
pub fn pad_right(text: &str, width: usize) -> String {
    todo!("dùng format! với căn trái và width động")
}

/// Bài 1.4: in số có dấu `+` với số không âm, ví dụ `+7`.
pub fn signed_with_plus(value: i32) -> String {
    todo!("dùng format! với cờ + để luôn hiện dấu của số")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_fraction_with_display() {
        let half = Fraction {
            numerator: 1,
            denominator: 2,
        };
        assert_eq!(half.to_string(), "1/2");
        assert_eq!(
            Fraction {
                numerator: -3,
                denominator: 4
            }
            .to_string(),
            "-3/4"
        );
    }

    #[test]
    fn formats_byte_as_two_hex_digits() {
        assert_eq!(hex_dump(0), "0x00");
        assert_eq!(hex_dump(15), "0x0f");
        assert_eq!(hex_dump(255), "0xff");
    }

    #[test]
    fn pads_text_to_width() {
        assert_eq!(pad_right("rust", 6), "rust  ");
        assert_eq!(pad_right("rust", 2), "rust");
        assert_eq!(pad_right("", 3), "   ");
    }

    #[test]
    fn shows_explicit_plus_sign() {
        assert_eq!(signed_with_plus(7), "+7");
        assert_eq!(signed_with_plus(-7), "-7");
        assert_eq!(signed_with_plus(0), "+0");
    }
}
