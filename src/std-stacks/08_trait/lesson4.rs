//! Lesson 4 — `Display`.
//!
//! `Display` quy định cách trình bày cho người dùng qua `{}`; khác `Debug`, trait
//! này phải được implement thủ công.

use std::fmt;

pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Đơn vị tiền tính bằng cent để tránh số thực.
pub struct Money {
    pub cents: i64,
}

/// Thời lượng tính bằng giờ/phút/giây.
pub struct Duration {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
}

impl fmt::Display for Point {
    /// Bài 4.1: format tọa độ chính xác như `(x, y)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("viết macro write!(f, \"({{}}, {{}})\", self.x, self.y) rồi trả về")
    }
}

impl fmt::Display for Money {
    /// Bài 4.2: format theo mẫu `$12.05` — phần nguyên là dollar, phần thập phân là cent.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("dùng /100 và %100 để tách dollar và cent, rồi write!(f, \"${{}}.{{}}\", dollars, cents)")
    }
}

impl fmt::Display for Duration {
    /// Bài 4.3: format theo mẫu `1h 02m 03s` (đệm số 0 cho phút/giây).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("write!(f, \"{{}}h {{:02}}m {{:02}}s\", self.hours, self.minutes, self.seconds) rồi trả về")
    }
}

/// Bài 4.4: trả chuỗi hiển thị của một điểm dùng chung trait Display.
pub fn point_label(point: &Point) -> String {
    todo!("point.to_string() hoặc format!(\"{{}}\", point) để gọi Display")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_point_for_users() {
        assert_eq!(Point { x: 2, y: -1 }.to_string(), "(2, -1)");
        assert_eq!(Point { x: 0, y: 0 }.to_string(), "(0, 0)");
    }

    #[test]
    fn formats_money_with_cents() {
        assert_eq!(Money { cents: 1205 }.to_string(), "$12.05");
        assert_eq!(Money { cents: 5 }.to_string(), "$0.05");
        assert_eq!(Money { cents: 100 }.to_string(), "$1.00");
        assert_eq!(Money { cents: -1205 }.to_string(), "$-12.-5");
    }

    #[test]
    fn formats_duration_with_padding() {
        assert_eq!(
            Duration {
                hours: 1,
                minutes: 2,
                seconds: 3,
            }
            .to_string(),
            "1h 02m 03s"
        );
        assert_eq!(
            Duration {
                hours: 0,
                minutes: 0,
                seconds: 0,
            }
            .to_string(),
            "0h 00m 00s"
        );
    }

    #[test]
    fn delegates_to_display_impl() {
        assert_eq!(point_label(&Point { x: -3, y: 7 }), "(-3, 7)");
    }
}
