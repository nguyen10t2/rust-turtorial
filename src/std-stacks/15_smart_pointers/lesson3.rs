//! Lesson 3 — interior mutability với `RefCell<T>` và dọn dẹp với `Drop`.
//!
//! `RefCell<T>` kiểm tra quy tắc mượn lúc chạy: nhiều borrow bất biến hoặc
//! một borrow mutable. `Drop` chạy khi giá trị bị hủy. Kết hợp `Rc<RefCell<T>>`
//! cho phép nhiều chủ sở hữu cùng sửa một dữ liệu.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
pub struct Counter {
    value: RefCell<i32>,
}

impl Counter {
    /// Bài 3.1: tạo bộ đếm bắt đầu từ `initial`.
    pub fn new(initial: i32) -> Self {
        todo!("Khởi tạo RefCell chứa giá trị ban đầu")
    }

    /// Bài 3.2: tăng bộ đếm thêm một.
    pub fn increment(&self) {
        todo!("Mượn mutable nội bộ và tăng giá trị")
    }

    /// Bài 3.3: đọc giá trị hiện tại.
    pub fn get(&self) -> i32 {
        todo!("Mượn bất biến nội bộ và đọc giá trị")
    }
}

pub struct DropFlag(Rc<Cell<bool>>);

impl DropFlag {
    /// Tạo một đối tượng sẽ đánh dấu cờ khi bị hủy.
    pub fn new(flag: Rc<Cell<bool>>) -> Self {
        Self(flag)
    }
}

impl Drop for DropFlag {
    fn drop(&mut self) {
        todo!("Đánh dấu cờ là true khi đối tượng bị hủy")
    }
}

/// Bài 3.4: cộng thêm `amount` vào bộ đếm được chia sẻ qua nhiều chủ sở hữu.
///
/// `Rc<RefCell<Counter>>` cho phép clone con trỏ chia sẻ rồi mượn mutable lúc chạy.
pub fn shared_add(counter: &Rc<RefCell<Counter>>, amount: i32) -> i32 {
    todo!("counter.borrow_mut() lấy &mut Counter, cộng amount vào giá trị rồi trả giá trị mới")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_can_be_mutated_through_shared_reference() {
        let counter = Counter::new(3);
        counter.increment();
        assert_eq!(counter.get(), 4);
    }

    #[test]
    fn counter_starts_at_the_given_value() {
        let counter = Counter::new(-2);
        assert_eq!(counter.get(), -2);
    }

    #[test]
    fn drop_runs_when_value_leaves_scope() {
        let flag = Rc::new(Cell::new(false));
        {
            let _guard = DropFlag::new(Rc::clone(&flag));
            assert!(!flag.get());
        }
        assert!(flag.get());
    }

    #[test]
    fn shared_owners_mutate_the_same_counter() {
        let counter = Rc::new(RefCell::new(Counter::new(10)));
        let other = Rc::clone(&counter);

        assert_eq!(shared_add(&counter, 5), 15);
        assert_eq!(other.borrow().get(), 15);
        assert_eq!(Rc::strong_count(&counter), 2);
    }
}
