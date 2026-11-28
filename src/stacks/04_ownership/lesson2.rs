//! Lesson 2 — Borrowing, references và lifetime.
//!
//! Immutable reference cho phép đọc; mutable reference cho phép sửa độc quyền.
//! Lifetime `'a` ràng buộc reference trả về với input, cho phép mượn slice từ
//! chính tham số đầu vào thay vì cấp phát String mới.

/// Bài 2.1: trả chuỗi dài hơn; nếu bằng độ dài thì trả `left`.
pub fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    todo!("so sánh độ dài byte; nếu left ngắn hơn thì trả right, ngược lại trả left")
}

/// Bài 2.2: nhân đôi các giá trị qua mutable slice.
pub fn double_values(values: &mut [i32]) {
    todo!("duyệt values.iter_mut() và nhân đôi từng phần tử tại chỗ")
}

/// Bài 2.3: trả về từ dài nhất trong danh sách, mượn từ input.
/// Danh sách rỗng trả `None`; nếu nhiều từ bằng dài nhất, trả từ đầu tiên gặp.
pub fn longest_of<'a>(words: &[&'a str]) -> Option<&'a str> {
    todo!("duyệt words, giữ từ có độ dài byte lớn nhất; danh sách rỗng trả None")
}

/// Bài 2.4: tách chuỗi tại dấu `sep` đầu tiên thành hai slice cùng mượn từ input.
pub fn split_once<'a>(text: &'a str, sep: char) -> Option<(&'a str, &'a str)> {
    todo!("dùng text.split_once(sep) để nhận Some((trước, sau)), không có dấu sep thì None")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_longer_borrow() {
        assert_eq!(longest("abc", "rust"), "rust");
        assert_eq!(longest("same", "size"), "same");
    }

    #[test]
    fn mutates_exclusively_borrowed_slice() {
        let mut values = [1, -2, 0];
        double_values(&mut values);
        assert_eq!(values, [2, -4, 0]);
    }

    #[test]
    fn finds_longest_borrowed_word() {
        assert_eq!(longest_of(&["hi", "rust", "go"]), Some("rust"));
        assert_eq!(longest_of(&["ab", "cd"]), Some("ab"));
        assert_eq!(longest_of(&[]), None);
    }

    #[test]
    fn splits_once_at_separator() {
        assert_eq!(split_once("key=value", '='), Some(("key", "value")));
        assert_eq!(split_once("a=b=c", '='), Some(("a", "b=c")));
        assert_eq!(split_once("novalue", '='), None);
    }
}