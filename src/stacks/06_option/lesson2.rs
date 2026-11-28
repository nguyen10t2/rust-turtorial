//! Lesson 2 — Biến đổi và kết hợp `Option`.
//!
//! Thực hành `map`, `and_then`, `or_else`, `filter`, `zip` và `unwrap_or_else`
//! để xử lý giá trị tùy chọn mà không cần unwrap mù quáng.

/// Bài 2.1: cộng điểm thưởng nếu có, dùng `map`/`unwrap_or` thay vì match tay.
pub fn score_with_bonus(base: u32, bonus: Option<u32>) -> u32 {
    todo!("bonus.map(|b| base + b).unwrap_or(base) hoặc dùng unwrap_or_else")
}

/// Bài 2.2: giữ số chỉ khi nó nằm trong khoảng [lo, hi], dùng `filter`.
pub fn clamp_present(value: Option<i32>, lo: i32, hi: i32) -> Option<i32> {
    todo!("value.filter(|v| *v >= lo && *v <= hi) — None đi xuyên suốt, ngoài khoảng cũng thành None")
}

/// Bài 2.3: ghép tên và tuổi thành cặp, chỉ khi cả hai đều có.
pub fn pair_person(name: Option<&str>, age: Option<u32>) -> Option<(String, u32)> {
    todo!("dùng name.zip(age) rồi map để chuyển (&str, u32) thành (String, u32)")
}

/// Bài 2.4: độ dài của username, rỗng nếu không có — dùng `map_or`.
pub fn username_len(name: Option<&str>) -> usize {
    todo!("name.map_or(0, |n| n.len()) để trả độ dài, mặc định 0 khi None")
}

/// Bài 2.5: nối chuỗi fallback — chuỗi có nội dung thì dùng, không thì đếm số lần rỗng.
pub fn first_non_empty<'a>(inputs: &[Option<&'a str>]) -> Option<&'a str> {
    todo!("inputs.iter().find(|s| matches!(s, Some(v) if !v.is_empty())) rồi copy ra Option<&str>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_bonus_when_present() {
        assert_eq!(score_with_bonus(10, Some(5)), 15);
        assert_eq!(score_with_bonus(10, None), 10);
        assert_eq!(score_with_bonus(0, Some(0)), 0);
    }

    #[test]
    fn keeps_value_only_inside_range() {
        assert_eq!(clamp_present(Some(5), 1, 10), Some(5));
        assert_eq!(clamp_present(Some(11), 1, 10), None);
        assert_eq!(clamp_present(Some(0), 1, 10), None);
        assert_eq!(clamp_present(None, 1, 10), None);
    }

    #[test]
    fn zips_only_when_both_sides_present() {
        assert_eq!(
            pair_person(Some("An"), Some(30)),
            Some((String::from("An"), 30))
        );
        assert_eq!(pair_person(Some("An"), None), None);
        assert_eq!(pair_person(None, Some(30)), None);
    }

    #[test]
    fn measures_username_length_with_default() {
        assert_eq!(username_len(Some("rust")), 4);
        assert_eq!(username_len(Some("")), 0);
        assert_eq!(username_len(None), 0);
    }

    #[test]
    fn picks_first_non_empty_string() {
        let inputs = vec![None, Some(""), Some("hi"), Some("yo")];
        assert_eq!(first_non_empty(&inputs), Some("hi"));
        assert_eq!(first_non_empty(&[None, Some("")]), None);
        assert_eq!(first_non_empty(&[]), None);
    }
}
