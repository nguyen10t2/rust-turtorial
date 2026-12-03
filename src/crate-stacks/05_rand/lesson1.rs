//! Lesson 1 — `random_range`, chọn phần tử và `shuffle`.
//!
//! Từ rand 0.10, các method tiện ích nằm ở trait `RngExt`; `rand::rng()` trả
//! thread-local RNG. Trong test nên dùng `StdRng::seed_from_u64` để tái lập được.

use rand::{Rng, RngExt, seq::IndexedRandom, seq::SliceRandom};

/// Bài 1.1: gieo xúc xắc 6 mặt (1..=6).
pub fn roll_dice<R: Rng + ?Sized>(rng: &mut R) -> u32 {
    todo!("dùng rng.random_range(1..=6)")
}

/// Bài 1.2: chọn ngẫu nhiên một phần tử; slice rỗng trả `None`.
pub fn pick<'a, T, R: Rng + ?Sized>(values: &'a [T], rng: &mut R) -> Option<&'a T> {
    todo!("dùng values.choose(rng) từ trait IndexedRandom")
}

/// Bài 1.3: trả bản sao đã xáo trộn, không đổi slice gốc.
pub fn shuffle_copy<T: Clone, R: Rng + ?Sized>(values: &[T], rng: &mut R) -> Vec<T> {
    todo!("tạo Vec bằng values.to_vec(), gọi shuffle(rng) từ SliceRandom rồi trả")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    fn rng() -> StdRng {
        StdRng::seed_from_u64(42)
    }

    #[test]
    fn rolls_only_valid_dice_values() {
        let mut rng = rng();
        for _ in 0..200 {
            let value = roll_dice(&mut rng);
            assert!((1..=6).contains(&value));
        }
    }

    #[test]
    fn picks_existing_elements_only() {
        let values = ["a", "b", "c"];
        let mut rng = rng();
        for _ in 0..50 {
            assert!(values.contains(pick(&values, &mut rng).unwrap()));
        }
        assert_eq!(pick::<&str, _>(&[], &mut rng), None);
    }

    #[test]
    fn shuffles_a_copy_without_changing_input() {
        let original = [1, 2, 3, 4, 5];
        let mut rng = rng();
        let shuffled = shuffle_copy(&original, &mut rng);

        assert_eq!(original, [1, 2, 3, 4, 5]);
        assert_eq!(shuffled.len(), original.len());

        let mut sorted = shuffled;
        sorted.sort();
        assert_eq!(sorted, original);
    }
}
