//! Lesson 2 — lấy mẫu không lặp, xác suất và tạo chuỗi ngẫu nhiên.

use rand::{Rng, RngExt, seq::IndexedRandom};

/// Bài 2.1: lấy tối đa `amount` phần tử khác nhau (không lặp).
pub fn sample_unique<T: Clone, R: Rng + ?Sized>(
    values: &[T],
    amount: usize,
    rng: &mut R,
) -> Vec<T> {
    todo!("dùng values.sample(rng, amount).cloned().collect()")
}

/// Bài 2.2: tạo `count` lần tung đồng xu với xác suất mặt ngửa 0.5.
pub fn coin_flips<R: Rng + ?Sized>(rng: &mut R, count: usize) -> Vec<bool> {
    todo!("dùng (0..count).map(|_| rng.random_bool(0.5)).collect()")
}

/// Bài 2.3: tạo mật khẩu gồm `length` ký tự lấy từ `alphabet`.
///
/// `alphabet` rỗng thì trả chuỗi rỗng.
pub fn random_password<R: Rng + ?Sized>(rng: &mut R, alphabet: &[char], length: usize) -> String {
    todo!(
        "nếu alphabet rỗng trả String::new(); ngược lại lặp length lần, chọn ký tự bằng alphabet.choose(rng) hoặc random_range"
    )
}

/// Bài 2.4: trả số ngẫu nhiên trong `0..=max`; `max == 0` luôn trả 0.
pub fn random_up_to<R: Rng + ?Sized>(rng: &mut R, max: u32) -> u32 {
    todo!("nếu max == 0 trả 0; ngược lại dùng rng.random_range(0..=max)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    fn rng() -> StdRng {
        StdRng::seed_from_u64(7)
    }

    #[test]
    fn samples_without_repetition() {
        let values = [10, 20, 30, 40, 50];
        let mut rng = rng();
        let sample = sample_unique(&values, 3, &mut rng);

        assert_eq!(sample.len(), 3);
        for value in &sample {
            assert!(values.contains(value));
        }
        let mut sorted = sample.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), sample.len());

        assert_eq!(sample_unique(&values, 99, &mut rng).len(), values.len());
        assert!(sample_unique::<i32, _>(&[], 2, &mut rng).is_empty());
    }

    #[test]
    fn flips_expected_number_of_coins() {
        let mut rng = rng();
        assert_eq!(coin_flips(&mut rng, 10).len(), 10);
        assert!(coin_flips(&mut rng, 0).is_empty());
    }

    #[test]
    fn builds_passwords_from_alphabet() {
        let alphabet: Vec<char> = "abc123".chars().collect();
        let mut rng = rng();
        let password = random_password(&mut rng, &alphabet, 12);

        assert_eq!(password.chars().count(), 12);
        assert!(password.chars().all(|ch| alphabet.contains(&ch)));
        assert_eq!(random_password(&mut rng, &[], 5), "");
    }

    #[test]
    fn stays_within_upper_bound() {
        let mut rng = rng();
        for _ in 0..100 {
            assert!(random_up_to(&mut rng, 5) <= 5);
        }
        assert_eq!(random_up_to(&mut rng, 0), 0);
    }
}
