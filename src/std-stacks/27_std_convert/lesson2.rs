//! Lesson 2 — chuyển đổi có thể thất bại với `TryFrom` và `FromStr`.

use std::str::FromStr;

#[derive(Debug, PartialEq, Eq)]
pub struct Port(u16);

impl FromStr for Port {
    type Err = String;

    /// Bài 2.1: port hợp lệ trong khoảng 1..=65535.
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        todo!("parse u16, map_err thành thông báo; nếu bằng 0 trả Err(\"port must be 1..=65535\")")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl TryFrom<&str> for Color {
    type Error = String;

    /// Bài 2.2: parse màu dạng `#rrggbb` (đúng 6 chữ số hex sau dấu `#`).
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        todo!(
            "bỏ tiền tố '#'; kiểm tra còn đúng 6 ký tự; parse từng cặp bằng u8::from_str_radix(pair, 16) và map_err; trả Color"
        )
    }
}

impl TryFrom<(u8, u8, u8)> for Color {
    type Error = String;

    /// Bài 2.3: luôn thành công nếu đã là ba `u8`.
    fn try_from(value: (u8, u8, u8)) -> Result<Self, Self::Error> {
        todo!("trả Ok(Color với red, green, blue lấy từ value.0, value.1, value.2)")
    }
}

/// Bài 2.4: parse port rồi cộng thêm `offset`, trả lỗi nếu vượt `u16::MAX`.
pub fn shifted_port(input: &str, offset: u16) -> Result<u16, String> {
    todo!("dùng Port::from_str(input)?, cộng offset bằng checked_add và ok_or_else khi tràn")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_ports() {
        assert_eq!("8080".parse::<Port>(), Ok(Port(8080)));
        assert_eq!(Port::from_str("1"), Ok(Port(1)));
        assert_eq!(Port::from_str("65535"), Ok(Port(65535)));
    }

    #[test]
    fn rejects_invalid_ports() {
        assert!("0".parse::<Port>().is_err());
        assert!("65536".parse::<Port>().is_err());
        assert!("x".parse::<Port>().is_err());
        assert!("".parse::<Port>().is_err());
    }

    #[test]
    fn parses_hex_colors() {
        assert_eq!(
            Color::try_from("#ff8800"),
            Ok(Color {
                red: 255,
                green: 136,
                blue: 0
            })
        );
        assert!(Color::try_from("ff8800").is_err());
        assert!(Color::try_from("#fff").is_err());
        assert!(Color::try_from("#gg0000").is_err());
    }

    #[test]
    fn builds_colors_from_tuples() {
        assert_eq!(
            Color::try_from((1, 2, 3)),
            Ok(Color {
                red: 1,
                green: 2,
                blue: 3
            })
        );
    }

    #[test]
    fn shifts_ports_with_overflow_check() {
        assert_eq!(shifted_port("8000", 80), Ok(8080));
        assert_eq!(shifted_port("65535", 0), Ok(65535));
        assert!(shifted_port("65535", 1).is_err());
        assert!(shifted_port("abc", 1).is_err());
    }
}
