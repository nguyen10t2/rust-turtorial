//! Lesson 5 — `if`, `else if` và biểu thức điều kiện.

/// Bài 5.1: FizzBuzz cho một số.
/// Bội của 3 và 5 trả `FizzBuzz`; chỉ 3 trả `Fizz`; chỉ 5 trả `Buzz`; còn lại `Other`.
pub fn fizz_buzz(number: u32) -> &'static str {
    todo!("kiểm tra chia hết cho 15 trước, rồi tới 3, rồi 5, còn lại Other")
}

/// Bài 5.2: quy đổi điểm 0..=100 thành xếp loại A/B/C/D; ngoài miền trả `Invalid`.
pub fn grade(score: u8) -> &'static str {
    todo!("score > 100 trả Invalid; >= 90 trả A, >= 80 B, >= 70 C, còn lại D")
}

/// Bài 5.3: phân loại tam giác theo ba cạnh.
/// Trả `Invalid` nếu không lập được tam giác; `Equilateral`, `Isosceles`, `Scalene`.
pub fn triangle_type(a: u32, b: u32, c: u32) -> &'static str {
    todo!(
        "nếu một cạnh bằng 0 hoặc tổng hai cạnh không lớn hơn cạnh còn lại trả Invalid; \
         rồi ba cạnh bằng nhau / hai cạnh bằng nhau / còn lại Scalene"
    )
}

/// Bài 5.4: trả số ngày của tháng 1..=12; tháng không hợp lệ trả `None`.
pub fn days_in_month(month: u8) -> Option<u8> {
    todo!("tháng 2 trả 28; 1,3,5,7,8,10,12 trả 31; 4,6,9,11 trả 30; ngoài 1..=12 trả None")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_fizz_buzz_cases() {
        assert_eq!(fizz_buzz(3), "Fizz");
        assert_eq!(fizz_buzz(5), "Buzz");
        assert_eq!(fizz_buzz(15), "FizzBuzz");
        assert_eq!(fizz_buzz(7), "Other");
    }

    #[test]
    fn classifies_score_ranges() {
        assert_eq!(grade(100), "A");
        assert_eq!(grade(85), "B");
        assert_eq!(grade(70), "C");
        assert_eq!(grade(69), "D");
    }

    #[test]
    fn classifies_triangles() {
        assert_eq!(triangle_type(3, 3, 3), "Equilateral");
        assert_eq!(triangle_type(3, 3, 5), "Isosceles");
        assert_eq!(triangle_type(3, 4, 5), "Scalene");
        assert_eq!(triangle_type(1, 2, 9), "Invalid");
        assert_eq!(triangle_type(0, 4, 5), "Invalid");
    }

    #[test]
    fn returns_days_in_month() {
        assert_eq!(days_in_month(2), Some(28));
        assert_eq!(days_in_month(7), Some(31));
        assert_eq!(days_in_month(11), Some(30));
        assert_eq!(days_in_month(13), None);
    }
}