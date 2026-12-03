//! Lesson 4 — Function, parameter, return value và expression.
//!
//! Rust function kết thúc bằng expression để trả giá trị; `return` thường chỉ cần
//! cho early return. Kiểu tham số và kiểu trả về được khai báo tường minh.

/// Bài 4.1: tính chu vi hình chữ nhật.
pub fn rectangle_perimeter(width: u32, height: u32) -> u32 {
    todo!("cộng width và height rồi nhân 2")
}

/// Bài 4.2: trả về giá trị lớn hơn; nếu bằng nhau thì trả `left`.
pub fn max_value(left: i32, right: i32) -> i32 {
    todo!("nếu left nhỏ hơn right thì trả right, ngược lại trả left")
}

/// Bài 4.3: kẹp `value` vào đoạn `[lo, hi]` bằng một biểu thức `if`.
/// Giả sử `lo <= hi`.
pub fn clamp(value: i32, lo: i32, hi: i32) -> i32 {
    todo!("dùng if như một biểu thức: nhỏ hơn lo trả lo, lớn hơn hi trả hi, còn lại value")
}

/// Bài 4.4: tính 2 mũ `exp` bằng kiểu `u64`.
pub fn power_of_two(exp: u32) -> u64 {
    todo!("dùng 2u64.pow(exp)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_from_parameters() {
        assert_eq!(rectangle_perimeter(3, 4), 14);
        assert_eq!(rectangle_perimeter(0, 5), 10);
    }

    #[test]
    fn returns_maximum_value() {
        assert_eq!(max_value(4, 9), 9);
        assert_eq!(max_value(-2, -7), -2);
        assert_eq!(max_value(5, 5), 5);
    }

    #[test]
    fn clamps_value_into_range() {
        assert_eq!(clamp(5, 1, 10), 5);
        assert_eq!(clamp(-3, 1, 10), 1);
        assert_eq!(clamp(99, 1, 10), 10);
    }

    #[test]
    fn computes_powers_of_two() {
        assert_eq!(power_of_two(0), 1);
        assert_eq!(power_of_two(1), 2);
        assert_eq!(power_of_two(10), 1024);
    }
}