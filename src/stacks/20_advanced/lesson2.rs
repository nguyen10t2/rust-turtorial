//! Lesson 2 — Associated types.
//!
//! Associated type gắn một kiểu kết quả với implementation của trait, thay vì
//! truyền type parameter lặp lại ở mọi nơi.

pub trait Values {
    type Item;
    fn values(&self) -> Vec<Self::Item>;
}

pub struct Numbers(pub Vec<i32>);

impl Values for Numbers {
    type Item = i32;

    fn values(&self) -> Vec<Self::Item> {
        todo!("Clone self.0 hoặc dùng iter().cloned().collect() để trả Vec")
    }
}

pub struct Words(pub Vec<String>);

impl Values for Words {
    type Item = String;

    fn values(&self) -> Vec<Self::Item> {
        todo!("Clone từng phần tử self.0 thành Vec<String>")
    }
}

/// Bài 2.1: cộng giá trị từ mọi nguồn `Values<Item = i32>`.
pub fn sum_values(source: &impl Values<Item = i32>) -> i32 {
    todo!("Gọi source.values() rồi dùng iter().sum() để cộng")
}

/// Bài 2.2: nối các chuỗi từ nguồn `Values<Item = String>` bằng dấu cách.
///
/// Trả chuỗi rỗng khi nguồn không có phần tử.
pub fn join_words(source: &impl Values<Item = String>) -> String {
    todo!("Gọi source.values() rồi nối bằng join(\" \")")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_values_through_associated_type() {
        assert_eq!(sum_values(&Numbers(vec![1, 2, 3])), 6);
        assert_eq!(sum_values(&Numbers(vec![])), 0);
        assert_eq!(sum_values(&Numbers(vec![-2, 2])), 0);
    }

    #[test]
    fn clones_words_without_consuming_source() {
        let source = Words(vec![String::from("rust"), String::from("book")]);
        assert_eq!(source.values(), vec!["rust", "book"]);
        // Nguồn vẫn dùng được sau khi gọi values().
        assert_eq!(source.values().len(), 2);
    }

    #[test]
    fn joins_words_with_spaces() {
        let source = Words(vec![
            String::from("hello"),
            String::from("rust"),
            String::from("world"),
        ]);
        assert_eq!(join_words(&source), "hello rust world");
        assert_eq!(join_words(&Words(vec![])), "");
    }
}
