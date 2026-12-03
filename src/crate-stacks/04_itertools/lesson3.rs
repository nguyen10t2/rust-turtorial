//! Lesson 3 — tổ hợp, hoán vị và tích Descartes.

use itertools::Itertools;

/// Bài 3.1: mọi cặp không lặp (thứ tự không quan trọng), giữ thứ tự đầu vào.
pub fn pairs(values: &[i32]) -> Vec<Vec<i32>> {
    todo!("dùng values.iter().copied().combinations(2).collect()")
}

/// Bài 3.2: mọi hoán vị độ dài `k`.
pub fn permutations_of(values: &[i32], k: usize) -> Vec<Vec<i32>> {
    todo!("dùng values.iter().copied().permutations(k).collect()")
}

/// Bài 3.3: tích Descartes giữa hai slice.
pub fn product(left: &[i32], right: &[char]) -> Vec<(i32, char)> {
    todo!("dùng left.iter().copied().cartesian_product(right.iter().copied()).collect()")
}

/// Bài 3.4: các cặp có thứ tự từ hai slice, bỏ qua cặp trùng giá trị.
pub fn unequal_pairs(left: &[i32], right: &[i32]) -> Vec<(i32, i32)> {
    todo!("dùng cartesian_product rồi filter(|(a, b)| a != b)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_combinations() {
        assert_eq!(pairs(&[1, 2, 3]), vec![vec![1, 2], vec![1, 3], vec![2, 3]]);
        assert_eq!(pairs(&[1]), Vec::<Vec<i32>>::new());
        assert_eq!(pairs(&[]), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn builds_permutations_of_length_k() {
        assert_eq!(permutations_of(&[1, 2], 2), vec![vec![1, 2], vec![2, 1]]);
        assert_eq!(permutations_of(&[1, 2], 0), vec![Vec::<i32>::new()]);
        assert_eq!(permutations_of(&[1], 2), Vec::<Vec<i32>>::new());
    }

    #[test]
    fn builds_cartesian_product() {
        assert_eq!(
            product(&[1, 2], &['a', 'b']),
            vec![(1, 'a'), (1, 'b'), (2, 'a'), (2, 'b')]
        );
        assert!(product(&[], &['a']).is_empty());
    }

    #[test]
    fn filters_equal_value_pairs() {
        assert_eq!(
            unequal_pairs(&[1, 2], &[2, 3]),
            vec![(1, 2), (1, 3), (2, 3)]
        );
        assert!(unequal_pairs(&[], &[1]).is_empty());
    }
}
