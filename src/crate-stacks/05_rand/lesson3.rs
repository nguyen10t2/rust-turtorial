//! Lesson 3 — `Alphanumeric`, weighted choice và `sample_array`.

use rand::{
    Rng, RngExt,
    distr::{Alphanumeric, Distribution, weighted::WeightedIndex},
    seq::IndexedRandom,
};

/// Bài 3.1: sinh mã gồm `length` ký tự chữ/số.
pub fn alphanumeric_code<R: Rng + ?Sized>(rng: &mut R, length: usize) -> String {
    todo!("dùng rng.sample_iter(Alphanumeric).take(length).map(char::from).collect()")
}

/// Bài 3.2: chọn phần tử theo trọng số; trọng số sai (rỗng/lệch) trả `None`.
pub fn pick_weighted<'a, T, R: Rng + ?Sized>(
    values: &'a [T],
    weights: &[u32],
    rng: &mut R,
) -> Option<&'a T> {
    todo!(
        "tạo WeightedIndex::new(weights).ok()?, lấy index = dist.sample(rng), trả values.get(index)"
    )
}

/// Bài 3.3: lấy đúng 2 phần tử khác nhau dưới dạng mảng cố định.
pub fn sample_pair<T: Clone, R: Rng + ?Sized>(values: &[T], rng: &mut R) -> Option<[T; 2]> {
    todo!("dùng values.sample_array::<R, 2>(rng) hoặc values.sample_array(rng) với type inference")
}

/// Bài 3.4: chọn ngẫu nhiên một phần tử, trả `None` nếu slice rỗng.
pub fn choose_one<'a, T, R: Rng + ?Sized>(values: &'a [T], rng: &mut R) -> Option<&'a T> {
    todo!("dùng values.choose(rng)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    fn rng() -> StdRng {
        StdRng::seed_from_u64(11)
    }

    #[test]
    fn builds_alphanumeric_codes() {
        let mut rng = rng();
        let code = alphanumeric_code(&mut rng, 16);
        assert_eq!(code.len(), 16);
        assert!(code.chars().all(|ch| ch.is_ascii_alphanumeric()));
        assert_eq!(alphanumeric_code(&mut rng, 0), "");
    }

    #[test]
    fn respects_weights() {
        let values = ["a", "b", "c"];
        let mut rng = rng();
        for _ in 0..20 {
            assert_eq!(pick_weighted(&values, &[0, 0, 1], &mut rng), Some(&"c"));
        }
        assert_eq!(pick_weighted(&values, &[], &mut rng), None);
        assert_eq!(pick_weighted(&values, &[1, 1], &mut rng), None);
        assert_eq!(pick_weighted(&values, &[0, 0, 0], &mut rng), None);
    }

    #[test]
    fn samples_fixed_pairs() {
        let values = [1, 2, 3, 4];
        let mut rng = rng();
        let pair = sample_pair(&values, &mut rng).unwrap();
        assert_eq!(pair.len(), 2);
        assert_ne!(pair[0], pair[1]);
        assert!(values.contains(&pair[0]));
        assert!(values.contains(&pair[1]));

        assert_eq!(sample_pair(&[1], &mut rng), None);
        assert_eq!(sample_pair::<i32, _>(&[], &mut rng), None);
    }

    #[test]
    fn chooses_from_non_empty_slices() {
        let values = ["x", "y"];
        let mut rng = rng();
        assert!(values.contains(choose_one(&values, &mut rng).unwrap()));
        assert_eq!(choose_one::<&str, _>(&[], &mut rng), None);
    }
}
