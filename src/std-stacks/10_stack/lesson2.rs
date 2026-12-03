//! Lesson 2 — Ứng dụng stack: chuyển hệ cơ số, kiểm tra palindrome, lịch sử undo/redo.

use crate::std_stacks::stack::lesson1::Stack;

/// Bài 2.1: chuyển số thập phân sang hệ cơ số `base` (2–16).
///
/// Chữ số 10–15 được ghi là `a`–`f`. Số 0 trả `"0"`. Vì phép chia liên tục cho ra
/// chữ số theo thứ tự ngược, stack (LIFO) là chỗ lưu tự nhiên để đảo lại.
pub fn to_base(mut n: u32, base: u32) -> String {
    todo!(
        "nếu n == 0 thì trả \"0\"; while n > 0: push chữ số n % base vào Stack, rồi n /= base; \
         cuối cùng pop liên tục, đổi chữ số >= 10 thành ký tự (b'a' + digit - 10) và nối thành String"
    )
}

/// Bài 2.2: kiểm tra chuỗi có phải palindrome bằng stack.
///
/// Bỏ qua ký tự không phải chữ/số và so không phân biệt chữ hoa/thường. Vì không
/// dùng `chars().rev()`, hãy push nửa đầu chuỗi rồi đối chiếu với nửa sau.
pub fn is_palindrome(text: &str) -> bool {
    todo!(
        "lọc text thành Vec<char> chỉ gồm chữ/số dạng thường (filter + to_ascii_lowercase); \
         push nửa đầu vào Stack; duyệt nửa sau, mỗi ký tự phải khớp với pop(); so số lượng phần tử lẻ phù hợp"
    )
}

/// Bài 2.3: lịch sử soạn thảo có undo/redo bằng hai stack.
///
/// Stack `undo` giữ các trạng thái đã bị thay thế, stack `redo` giữ các trạng thái
/// vừa được hoàn tác. Một lần `edit` mới sẽ xoá sạch nhánh redo.
#[derive(Debug, Default)]
pub struct TextHistory {
    current: String,
    undo: Stack<String>,
    redo: Stack<String>,
}

impl TextHistory {
    /// Bài 2.3a: tạo lịch sử bắt đầu từ một bản nháp.
    pub fn new(initial: &str) -> Self {
        todo!(
            "trả TextHistory {{ current: initial.to_string(), undo: Stack::new(), redo: Stack::new() }}"
        )
    }

    /// Bài 2.3b: ghi nhận một lần thay đổi nội dung.
    pub fn edit(&mut self, new_text: &str) {
        todo!(
            "push bản current hiện tại vào self.undo, rồi gán self.current = new_text.to_string(); đồng thời dọn sạch self.redo (pop đến khi rỗng)"
        )
    }

    /// Bài 2.3c: hoàn tác một bước; trả `false` nếu không còn gì để hoàn tác.
    pub fn undo(&mut self) -> bool {
        todo!(
            "nếu self.undo rỗng thì trả false; nếu không: push current vào redo, gán current = pop() từ undo, trả true"
        )
    }

    /// Bài 2.3d: làm lại một bước vừa hoàn tác; trả `false` nếu không thể.
    pub fn redo(&mut self) -> bool {
        todo!(
            "nếu self.redo rỗng thì trả false; nếu không: push current vào undo, gán current = pop() từ redo, trả true"
        )
    }

    /// Bài 2.3e: nội dung hiện tại.
    pub fn current(&self) -> &str {
        todo!("trả self.current dạng &str")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_various_bases() {
        assert_eq!(to_base(0, 2), "0");
        assert_eq!(to_base(10, 2), "1010");
        assert_eq!(to_base(255, 16), "ff");
        assert_eq!(to_base(255, 2), "11111111");
        assert_eq!(to_base(7, 8), "7");
        assert_eq!(to_base(16, 16), "10");
        assert_eq!(to_base(100, 10), "100");
    }

    #[test]
    fn detects_palindromes_ignoring_case_and_punctuation() {
        assert!(is_palindrome("level"));
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(is_palindrome(""));
        assert!(is_palindrome("!!"));
        assert!(!is_palindrome("rust"));
        assert!(!is_palindrome("ab"));
    }

    #[test]
    fn undoes_and_redoes_edits() {
        let mut history = TextHistory::new("first");
        assert_eq!(history.current(), "first");

        history.edit("second");
        history.edit("third");
        assert_eq!(history.current(), "third");

        assert!(history.undo());
        assert_eq!(history.current(), "second");
        assert!(history.undo());
        assert_eq!(history.current(), "first");
        assert!(!history.undo());
        assert_eq!(history.current(), "first");

        assert!(history.redo());
        assert_eq!(history.current(), "second");
        assert!(history.redo());
        assert_eq!(history.current(), "third");
        assert!(!history.redo());
    }

    #[test]
    fn new_edit_clears_redo_branch() {
        let mut history = TextHistory::new("a");
        history.edit("b");
        assert!(history.undo());
        assert_eq!(history.current(), "a");

        history.edit("c");
        assert!(!history.redo());
        assert_eq!(history.current(), "c");
        assert!(history.undo());
        assert_eq!(history.current(), "a");
    }
}
