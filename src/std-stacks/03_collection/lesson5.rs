//! Lesson 5 — `HashMap<K, V>`.
//!
//! `HashMap` lưu các cặp key/value. Bài tập dùng Entry API, `get_or_insert_with`
//! và duyệt map để thêm, cập nhật hoặc tổng hợp giá trị theo key.

use std::collections::HashMap;

/// Bài 5.1: đếm từng từ, không phân biệt hoa thường.
/// Tách từ theo whitespace; dấu câu vẫn thuộc về từ.
pub fn word_counts(text: &str) -> HashMap<String, usize> {
    todo!("tách từ theo whitespace, chuyển chữ thường, dùng Entry API để đếm từng từ vào HashMap")
}

/// Bài 5.2: nhóm các từ theo chữ cái đầu tiên (giữ nguyên hoa/thường).
/// Mỗi nhóm là Vec các slice mượn từ `words`.
pub fn first_char_groups<'a>(words: &[&'a str]) -> HashMap<char, Vec<&'a str>> {
    todo!("duyệt words, lấy ký tự đầu bằng chars().next(); dùng Entry API (hoặc get_or_insert_with) để push vào nhóm")
}

/// Bài 5.3: trả về `(key, value)` có giá trị lớn nhất trong map.
/// Map rỗng trả `None`; nếu nhiều phần tử bằng max, trả phần tử duyệt tới trước.
pub fn max_entry(scores: &HashMap<String, i32>) -> Option<(&str, i32)> {
    todo!("duyệt map bằng iter(), giữ cặp có value lớn nhất; trả (key dạng &str, value)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_case_insensitively() {
        let counts = word_counts("Rust rust BORROW");
        assert_eq!(counts.get("rust"), Some(&2));
        assert_eq!(counts.get("borrow"), Some(&1));
        assert!(word_counts("  ").is_empty());
    }

    #[test]
    fn groups_words_by_first_char() {
        let groups = first_char_groups(&["apple", "avocado", "banana"]);
        assert_eq!(groups.get(&'a'), Some(&vec!["apple", "avocado"]));
        assert_eq!(groups.get(&'b'), Some(&vec!["banana"]));
        assert!(first_char_groups(&[]).is_empty());
    }

    #[test]
    fn finds_max_scoring_entry() {
        let mut scores = HashMap::new();
        scores.insert(String::from("an"), 5);
        scores.insert(String::from("binh"), 9);
        assert_eq!(max_entry(&scores), Some(("binh", 9)));
        assert_eq!(max_entry(&HashMap::new()), None);
    }
}