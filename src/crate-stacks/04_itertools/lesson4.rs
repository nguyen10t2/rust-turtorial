//! Lesson 4 — nhóm theo key, merge các dãy đã sắp xếp và unzip.

use std::collections::HashMap;

use itertools::Itertools;

/// Bài 4.1: nhóm các từ theo độ dài.
pub fn group_by_length<'a>(words: &[&'a str]) -> HashMap<usize, Vec<&'a str>> {
    todo!("dùng words.iter().copied().into_group_map_by(|word| word.len())")
}

/// Bài 4.2: trộn hai dãy đã sắp xếp tăng dần thành một dãy tăng dần.
pub fn merge_sorted(left: &[i32], right: &[i32]) -> Vec<i32> {
    todo!("dùng left.iter().copied().merge(right.iter().copied()).collect()")
}

/// Bài 4.3: trộn nhiều dãy đã sắp xếp bằng `kmerge`.
pub fn kmerge_sorted(lists: &[Vec<i32>]) -> Vec<i32> {
    todo!("dùng lists.iter().cloned().kmerge().collect()")
}

/// Bài 4.4: tách các cặp `(i32, char)` thành hai Vec.
pub fn unzip_pairs(pairs: &[(i32, char)]) -> (Vec<i32>, Vec<char>) {
    todo!("dùng pairs.iter().copied().multiunzip()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_words_by_length() {
        let groups = group_by_length(&["a", "bb", "cc", "ddd"]);
        assert_eq!(groups.get(&1).unwrap(), &vec!["a"]);
        assert_eq!(groups.get(&2).unwrap(), &vec!["bb", "cc"]);
        assert_eq!(groups.get(&3).unwrap(), &vec!["ddd"]);
        assert!(group_by_length(&[]).is_empty());
    }

    #[test]
    fn merges_sorted_sequences() {
        assert_eq!(merge_sorted(&[1, 3, 5], &[2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(merge_sorted(&[1, 2], &[]), vec![1, 2]);
    }

    #[test]
    fn kmerges_many_sorted_sequences() {
        let lists = vec![vec![1, 4], vec![2, 5], vec![3, 6]];
        assert_eq!(kmerge_sorted(&lists), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(kmerge_sorted(&[]), Vec::<i32>::new());
    }

    #[test]
    fn unzips_pairs() {
        assert_eq!(
            unzip_pairs(&[(1, 'a'), (2, 'b')]),
            (vec![1, 2], vec!['a', 'b'])
        );
        assert_eq!(unzip_pairs(&[]), (Vec::<i32>::new(), Vec::<char>::new()));
    }
}
