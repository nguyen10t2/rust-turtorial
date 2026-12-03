//! Lesson 2 — `chunk_by`, `dedup`, `unique_by` và `sorted`.

use itertools::Itertools;

/// Bài 2.1: nhóm các giá trị liền kề theo tính chẵn/lẻ.
///
/// Ví dụ `[1, 3, 2, 4, 5]` → `[[1, 3], [2, 4], [5]]`.
pub fn chunk_by_parity(values: &[i32]) -> Vec<Vec<i32>> {
    todo!(
        "dùng values.iter().copied().chunk_by(|n| n % 2 == 0).into_iter().map(|(_, group)| group.collect()).collect()"
    )
}

/// Bài 2.2: bỏ các phần tử trùng *liền kề*, giữ thứ tự.
pub fn dedup_consecutive(values: &[i32]) -> Vec<i32> {
    todo!("dùng values.iter().copied().dedup().collect()")
}

/// Bài 2.3: sắp xếp các từ rồi nối bằng dấu phẩy.
pub fn sorted_join(words: &[&str]) -> String {
    todo!("dùng words.iter().sorted().join(\",\")")
}

/// Bài 2.4: giữ từ đầu tiên cho mỗi độ dài khác nhau.
pub fn unique_by_length<'a>(words: &[&'a str]) -> Vec<&'a str> {
    todo!("dùng words.iter().copied().unique_by(|word| word.len()).collect()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_adjacent_values_by_parity() {
        assert_eq!(
            chunk_by_parity(&[1, 3, 2, 4, 5]),
            vec![vec![1, 3], vec![2, 4], vec![5]]
        );
        assert_eq!(chunk_by_parity(&[]), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn removes_only_adjacent_duplicates() {
        assert_eq!(dedup_consecutive(&[1, 1, 2, 1, 1]), vec![1, 2, 1]);
        assert_eq!(dedup_consecutive(&[]), Vec::<i32>::new());
    }

    #[test]
    fn sorts_and_joins_words() {
        assert_eq!(sorted_join(&["rust", "c", "go"]), "c,go,rust");
        assert_eq!(sorted_join(&[]), "");
    }

    #[test]
    fn keeps_first_word_per_length() {
        assert_eq!(
            unique_by_length(&["a", "bb", "cc", "ddd"]),
            vec!["a", "bb", "ddd"]
        );
        assert!(unique_by_length(&[]).is_empty());
    }
}
