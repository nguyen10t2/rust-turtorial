//! Lesson 4 — seed, `fill`, `random_iter` và RNG nhỏ.

use rand::{
    Rng, RngExt, SeedableRng,
    rngs::{SmallRng, StdRng},
};

/// Bài 4.1: sinh `count` số từ seed cố định; cùng seed phải cho cùng dãy.
pub fn seeded_values(seed: u64, count: usize) -> Vec<u32> {
    todo!("tạo StdRng::seed_from_u64(seed), dùng (&mut rng).random_iter().take(count).collect()")
}

/// Bài 4.2: điền ngẫu nhiên `len` byte vào buffer.
pub fn fill_buffer<R: Rng + ?Sized>(rng: &mut R, len: usize) -> Vec<u8> {
    todo!("tạo vec![0u8; len], gọi rng.fill(&mut buffer), trả buffer")
}

/// Bài 4.3: lấy hai số liên tiếp từ một RNG seed; gọi lại cùng seed cho cùng cặp.
pub fn seeded_pair(seed: u64) -> (u32, u32) {
    todo!("tạo StdRng::seed_from_u64(seed), trả (rng.random(), rng.random())")
}

/// Bài 4.4: lấy một số từ `SmallRng` (RNG nhẹ, phù hợp code không cần bảo mật).
pub fn small_rng_value(seed: u64) -> u32 {
    todo!("tạo SmallRng::seed_from_u64(seed) rồi gọi rng.random()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_produces_same_sequence() {
        assert_eq!(seeded_values(7, 5), seeded_values(7, 5));
        assert_ne!(seeded_values(7, 5), seeded_values(8, 5));
        assert_eq!(seeded_values(7, 0), Vec::<u32>::new());
        assert_eq!(seeded_values(7, 5).len(), 5);
    }

    #[test]
    fn fills_buffers_with_requested_length() {
        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(fill_buffer(&mut rng, 32).len(), 32);
        assert!(fill_buffer(&mut rng, 0).is_empty());
    }

    #[test]
    fn reproduces_pairs_and_small_rng_values() {
        assert_eq!(seeded_pair(99), seeded_pair(99));
        assert_eq!(small_rng_value(3), small_rng_value(3));
        assert_ne!(small_rng_value(3), small_rng_value(4));
    }
}
