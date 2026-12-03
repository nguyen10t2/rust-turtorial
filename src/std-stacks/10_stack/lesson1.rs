//! Lesson 1 — Tự xây dựng stack generic từ `Vec<T>`.
//!
//! Stack theo LIFO: phần tử thêm cuối được lấy ra trước. `pop`/`peek` trả `None`
//! khi rỗng; generic cho phép dùng stack với nhiều kiểu dữ liệu.

#[derive(Debug, PartialEq, Eq, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    /// Bài 1.1: tạo stack rỗng.
    pub fn new() -> Self {
        todo!("trả Self với items là Vec rỗng, ví dụ Self {{ items: vec![] }}")
    }

    /// Bài 1.2: thêm phần tử lên đỉnh stack.
    pub fn push(&mut self, item: T) {
        todo!("gọi self.items.push(item)")
    }

    /// Bài 1.3: lấy phần tử trên đỉnh.
    pub fn pop(&mut self) -> Option<T> {
        todo!("gọi self.items.pop() để lấy và trả phần tử cuối, None nếu rỗng")
    }

    /// Bài 1.4: xem phần tử trên đỉnh bằng reference.
    pub fn peek(&self) -> Option<&T> {
        todo!("gọi self.items.last() để mượn phần tử cuối, None nếu rỗng")
    }

    /// Bài 1.5: trả số phần tử.
    pub fn len(&self) -> usize {
        todo!("trả self.items.len()")
    }

    /// Bài 1.6: kiểm tra stack rỗng.
    pub fn is_empty(&self) -> bool {
        todo!("trả self.items.is_empty()")
    }

    /// Bài 1.7: mượn phần tử trên đỉnh để sửa đổi tại chỗ.
    ///
    /// Trả `None` nếu stack rỗng. Hữu ích khi muốn tăng giá trị đỉnh mà không
    /// phải pop rồi push lại.
    pub fn top_mut(&mut self) -> Option<&mut T> {
        todo!("gọi self.items.last_mut() để mượn phần tử cuối dạng &mut, None nếu rỗng")
    }

    /// Bài 1.8: đổi chỗ hai phần tử trên đỉnh.
    ///
    /// Trả `false` và không đổi gì nếu stack có ít hơn 2 phần tử; `true` nếu đổi
    /// thành công. Thứ tự hai phần tử trên đỉnh bị đảo.
    pub fn swap_top(&mut self) -> bool {
        todo!(
            "nếu self.len() < 2 thì trả false; lấy n = self.items.len() rồi đổi chỗ self.items[n-1] và self.items[n-2] bằng std::mem::swap, trả true"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obeys_lifo_and_handles_empty_stack() {
        let mut stack = Stack::new();
        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
        assert_eq!(stack.pop(), None);
        assert_eq!(stack.peek(), None);

        stack.push(10);
        stack.push(20);
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.peek(), Some(&20));
        assert_eq!(stack.pop(), Some(20));
        assert_eq!(stack.pop(), Some(10));
        assert_eq!(stack.pop(), None);
        assert!(stack.is_empty());
    }

    #[test]
    fn supports_owned_values() {
        let mut stack = Stack::new();
        stack.push(String::from("Rust"));
        stack.push(String::from("Generic"));
        assert_eq!(stack.peek().map(String::as_str), Some("Generic"));
        assert_eq!(stack.pop().as_deref(), Some("Generic"));
        assert_eq!(stack.pop().as_deref(), Some("Rust"));
    }

    #[test]
    fn allows_mutating_the_top_in_place() {
        let mut stack = Stack::new();
        assert!(stack.top_mut().is_none());

        stack.push(1);
        stack.push(2);
        if let Some(top) = stack.top_mut() {
            *top += 10;
        }
        assert_eq!(stack.pop(), Some(12));
        assert_eq!(stack.pop(), Some(1));
    }

    #[test]
    fn swaps_only_when_two_elements_exist() {
        let mut stack = Stack::new();
        assert!(!stack.swap_top());

        stack.push(1);
        assert!(!stack.swap_top());
        assert_eq!(stack.peek(), Some(&1));

        stack.push(2);
        assert!(stack.swap_top());
        assert_eq!(stack.pop(), Some(1));
        assert_eq!(stack.pop(), Some(2));
    }

    #[test]
    fn swaps_char_stack_top() {
        let mut stack: Stack<char> = Stack::new();
        stack.push('a');
        stack.push('b');
        assert!(stack.swap_top());
        assert_eq!(stack.pop(), Some('a'));
        assert_eq!(stack.pop(), Some('b'));
    }
}
