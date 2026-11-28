//! Lesson 2 — Số thực `f32` và `f64`.
//!
//! `f64` có độ chính xác cao hơn và thường được chọn mặc định. Không so sánh số
//! thực bằng `==` khi kết quả đến từ phép tính; dùng sai số epsilon phù hợp.

/// Bài 2.1: đổi Celsius sang Fahrenheit theo công thức `C * 9 / 5 + 32`.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    todo!("nhân celsius với 9.0, chia 5.0 rồi cộng 32.0")
}

/// Bài 2.2: kiểm tra hai số thực gần bằng nhau trong sai số tuyệt đối `epsilon`.
/// Giả sử `epsilon >= 0`.
pub fn approx_equal(left: f64, right: f64, epsilon: f64) -> bool {
    todo!("lấy trị tuyệt đối của left - right rồi so sánh nhỏ hơn hoặc bằng epsilon")
}

/// Bài 2.3: tính cạnh huyền tam giác vuông từ hai cạnh góc vuông.
pub fn hypotenuse(a: f64, b: f64) -> f64 {
    todo!("tính căn bậc hai của a bình phương cộng b bình phương bằng sqrt")
}

/// Bài 2.4: làm tròn về phía 0 (cắt phần thập phân) rồi ép về `i64`.
/// Khác với `round`: 2.9 thành 2 và -2.9 thành -2.
pub fn truncate_to_i64(value: f64) -> i64 {
    todo!("ép kiểu value as i64; phép cast số thực sang nguyên sẽ cắt về phía 0")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_temperature() {
        assert!(approx_equal(celsius_to_fahrenheit(0.0), 32.0, 1e-10));
        assert!(approx_equal(celsius_to_fahrenheit(100.0), 212.0, 1e-10));
    }

    #[test]
    fn compares_with_tolerance() {
        assert!(approx_equal(0.1 + 0.2, 0.3, 1e-10));
        assert!(!approx_equal(1.0, 1.1, 0.01));
        assert!(approx_equal(5.0, 5.0, 0.0));
    }

    #[test]
    fn computes_hypotenuse() {
        assert!(approx_equal(hypotenuse(3.0, 4.0), 5.0, 1e-9));
        assert!(approx_equal(hypotenuse(0.0, 0.0), 0.0, 1e-9));
    }

    #[test]
    fn truncates_toward_zero() {
        assert_eq!(truncate_to_i64(2.9), 2);
        assert_eq!(truncate_to_i64(-2.9), -2);
        assert_eq!(truncate_to_i64(5.0), 5);
    }
}