//! Lesson 1 — `Option<T>`.
//!
//! `Option<T>` có hai biến thể `Some(T)` và `None`; dùng khi một giá trị có thể
//! không tồn tại thay vì dùng sentinel như `-1`. Các hàm dưới thao tác trên
//! slice, chuỗi và `Option` lồng nhau.

/// Bài 1.1: tìm vị trí phần tử đầu tiên chia hết cho `divisor`.
pub fn find_divisible(values: &[i32], divisor: i32) -> Option<usize> {
    todo!("duyệt values kèm chỉ số .iter().enumerate(), trả Some(i) của phần tử đầu tiên % divisor == 0; None nếu không có")
}

/// Bài 1.2: parse chuỗi thập lục phân `RRGGBB` thành bộ ba màu.
pub fn parse_hex_color(input: &str) -> Option<(u8, u8, u8)> {
    todo!("kiểm tra input có 6 ký tự, mỗi cặp 2 ký tự u8::from_str_radix(s, 16) đều thành công (dùng ?); trả (r, g, b)")
}

/// Bài 1.3: phần tử ở vị trí `index` của slice, None nếu ngoài phạm vi.
pub fn get(values: &[i32], index: usize) -> Option<i32> {
    todo!("dùng slice.get(index) rồi copy giá trị để trả Option<i32> thay vì Option<&i32>")
}

/// Bài 1.4: trả ký tự đầu của chuỗi, dùng `chars().next()`.
pub fn first_char(input: &str) -> Option<char> {
    todo!("input.chars().next() đã trả Option<char> đúng ý bài")
}

/// Bài 1.5: bóc một lớp `Option` lồng — chỉ `Some(Some(x))` mới trả Some.
pub fn flatten_outer(value: Option<Option<i32>>) -> Option<i32> {
    todo!("match value {{ Some(inner) => inner, None => None }} hoặc dùng phương thức flatten()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_first_divisible_index() {
        assert_eq!(find_divisible(&[1, 3, 8, 10], 4), Some(2));
        assert_eq!(find_divisible(&[1, 3], 2), None);
        assert_eq!(find_divisible(&[], 2), None);
        assert_eq!(find_divisible(&[5, 0], 1), Some(0));
    }

    #[test]
    fn parses_valid_and_rejects_invalid_hex() {
        assert_eq!(parse_hex_color("FF8000"), Some((255, 128, 0)));
        assert_eq!(parse_hex_color("000000"), Some((0, 0, 0)));
        assert_eq!(parse_hex_color("ZZ8000"), None);
        assert_eq!(parse_hex_color("FF80"), None);
        assert_eq!(parse_hex_color(""), None);
    }

    #[test]
    fn indexes_into_slice_safely() {
        let values = [10, 20, 30];
        assert_eq!(get(&values, 0), Some(10));
        assert_eq!(get(&values, 2), Some(30));
        assert_eq!(get(&values, 3), None);
    }

    #[test]
    fn reads_first_char() {
        assert_eq!(first_char("rust"), Some('r'));
        assert_eq!(first_char(""), None);
    }

    #[test]
    fn unwraps_only_fully_present_values() {
        assert_eq!(flatten_outer(Some(Some(7))), Some(7));
        assert_eq!(flatten_outer(Some(None)), None);
        assert_eq!(flatten_outer(None), None);
    }
}
