//! Lesson 3 — Declarative macro nhập môn.
//!
//! Macro được khai triển trước khi type-check. Ví dụ dưới đây chuyển một danh sách
//! expression thành `Vec`; bài mở rộng là thêm cú pháp lặp `make_vec![value; count]`.

#[macro_export]
macro_rules! make_vec {
    ($($value:expr),* $(,)?) => {
        ::std::vec![$($value),*]
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn builds_vectors_from_macro_arguments() {
        assert_eq!(crate::make_vec![1, 2, 3], vec![1, 2, 3]);
        assert_eq!(crate::make_vec!["rust", "book"], vec!["rust", "book"]);
        let empty: Vec<i32> = crate::make_vec![];
        assert_eq!(empty, Vec::<i32>::new());
    }
}
