//! Lesson 3 — `bool`, tuple và destructuring.
//!
//! `bool` chỉ có `true`/`false`; tuple gom các giá trị có thể khác kiểu hoặc khác ý nghĩa.

/// Bài 3.1: người từ 18 tuổi trở lên được xem là người trưởng thành.
pub fn is_adult(age: u8) -> bool {
    todo!("kiểm tra age lớn hơn hoặc bằng 18")
}

/// Bài 3.2: sắp xếp tuple thành `(nhỏ, lớn)` bằng destructuring.
pub fn order_pair(pair: (i32, i32)) -> (i32, i32) {
    todo!("destructuring pair thành (l, r); nếu l <= r giữ nguyên, ngược lại đổi chỗ")
}

/// Bài 3.3: tính trung điểm của hai điểm trong mặt phẳng.
/// Dùng destructuring để bóc `(x1, y1)` và `(x2, y2)` ra khỏi hai tuple.
pub fn midpoint(p: (f64, f64), q: (f64, f64)) -> (f64, f64) {
    todo!("destructuring p và q; trung điểm là trung bình cộng từng toạ độ")
}

/// Bài 3.4: năm nhuận chia hết cho 4, trừ các năm tròn thế kỷ không chia hết 400.
pub fn is_leap_year(year: u32) -> bool {
    todo!("chia hết 4 và (không chia hết 100 hoặc chia hết 400)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_boolean_condition() {
        assert!(!is_adult(17));
        assert!(is_adult(18));
    }

    #[test]
    fn orders_tuple_values() {
        assert_eq!(order_pair((2, 9)), (2, 9));
        assert_eq!(order_pair((9, 2)), (2, 9));
        assert_eq!(order_pair((4, 4)), (4, 4));
    }

    #[test]
    fn computes_midpoint_via_destructuring() {
        assert_eq!(midpoint((0.0, 0.0), (4.0, 6.0)), (2.0, 3.0));
        assert_eq!(midpoint((1.0, 1.0), (1.0, 1.0)), (1.0, 1.0));
    }

    #[test]
    fn detects_leap_years() {
        assert!(is_leap_year(2024));
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2023));
    }
}