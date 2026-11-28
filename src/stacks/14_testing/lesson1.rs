//! Lesson 1 — Unit test cho hàm thuần và tổ chức test helper.
//!
//! Unit test trong cùng module có thể gọi hàm private qua `super::*`. Các hàm
//! thuần (không I/O) dễ test ở các biên: giá trị 0, giá trị lớn nhất, đầu vào rỗng.
//! Hàm helper trong `mod tests` giúp giảm lặp khi dựng dữ liệu.

/// Bài 1.1: trả về giá trị tuyệt đối mà không làm tràn với `i32::MIN`.
///
/// Vì trị tuyệt đối của `i32::MIN` không biểu diễn được dưới dạng `i32`,
/// trường hợp đó phải trả `None`.
pub fn checked_abs(value: i32) -> Option<i32> {
    todo!("Trả Some trị tuyệt đối nếu biểu diễn được, ngược lại None")
}

/// Bài 1.2: chia đôi một số chẵn; trả `None` nếu số lẻ.
///
/// Hàm thuần có biên: số âm chẵn, số 0, số dương chẵn đều hợp lệ.
pub fn halve_even(value: i32) -> Option<i32> {
    todo!("Nếu value chia hết cho 2 trả Some(value / 2), ngược lại None")
}

/// Bài 1.3: gom các điểm số thành chữ cái (A/B/C/D/F).
///
/// `>= 90` A, `>= 80` B, `>= 70` C, `>= 60` D, còn lại F. Điểm ngoài 0..=100 là lỗi.
pub fn letter_grade(score: u32) -> Result<char, String> {
    todo!("Kiểm tra score <= 100 trước, rồi match theo các ngưỡng để trả chữ cái")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper: dựng nhanh một dải điểm để test nhiều ngưỡng cùng lúc.
    fn grades(values: &[u32]) -> Vec<Result<char, String>> {
        values.iter().map(|&value| letter_grade(value)).collect()
    }

    #[test]
    fn checks_absolute_value_boundaries() {
        assert_eq!(checked_abs(0), Some(0));
        assert_eq!(checked_abs(-7), Some(7));
        assert_eq!(checked_abs(i32::MAX), Some(i32::MAX));
        assert_eq!(checked_abs(i32::MIN), None);
    }

    #[test]
    fn halves_only_even_numbers() {
        assert_eq!(halve_even(0), Some(0));
        assert_eq!(halve_even(-8), Some(-4));
        assert_eq!(halve_even(6), Some(3));
        assert_eq!(halve_even(7), None);
        assert_eq!(halve_even(i32::MIN), Some(i32::MIN / 2));
    }

    #[test]
    fn maps_scores_to_letters_with_helper() {
        let results = grades(&[100, 95, 89, 70, 60, 0]);
        let letters: Vec<char> = results.into_iter().map(|grade| grade.unwrap()).collect();
        assert_eq!(letters, vec!['A', 'A', 'B', 'C', 'D', 'F']);
    }

    #[test]
    fn rejects_out_of_range_scores() {
        assert!(letter_grade(101).is_err());
        assert!(letter_grade(u32::MAX).is_err());
    }
}
