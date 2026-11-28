//! Lesson 1 — Generic function, struct và trait bounds.
//!
//! Dùng type parameter để tái sử dụng code; trait bound nêu hành vi cần thiết của T.

/// Bài 1.1: tìm phần tử lớn nhất; slice rỗng trả `None`.
pub fn largest<T: Copy + PartialOrd>(items: &[T]) -> Option<T> {
    todo!("lấy phần tử đầu bằng items.first()?, duyệt phần còn lại và giữ phần tử lớn nhất nhờ PartialOrd")
}

#[derive(Debug, PartialEq, Eq)]
pub struct Pair<T> {
    pub first: T,
    pub second: T,
}

impl<T> Pair<T> {
    /// Bài 1.0: tạo Pair từ hai giá trị cùng kiểu.
    pub fn new(first: T, second: T) -> Self {
        todo!("trả Pair {{ first, second }}")
    }

    /// Bài 1.2: áp một hàm lên cả hai trường, giữ cấu trúc Pair.
    ///
    /// Ví dụ: `Pair::new(1, 2).map_pair(|n| n * 10)` cho `Pair { first: 10, second: 20 }`.
    pub fn map_pair<U, F>(self, mut f: F) -> Pair<U>
    where
        F: FnMut(T) -> U,
    {
        todo!(
            "dùng lại self.first và self.second (self là sở hữu) rồi trả Pair {{ first: f(self.first), second: f(self.second) }}"
        )
    }

    /// Bài 1.3: gộp hai Pair cùng kiểu bằng một phép kết hợp.
    ///
    /// `merge` nhận hai trường đã gộp và trả một giá trị.
    pub fn merge<R, F>(self, other: Pair<T>, mut merge: F) -> (R, R)
    where
        F: FnMut(T, T) -> R,
    {
        todo!(
            "gọi merge cho từng cặp trường: (merge(self.first, other.first), merge(self.second, other.second))"
        )
    }
}

/// Bài 1.4: trả giá trị lớn hơn trong hai giá trị có thể so sánh.
///
/// Nêu rõ bound bằng `where` thay vì viết ngay sau `<...>`.
pub fn max_of<T>(a: T, b: T) -> T
where
    T: PartialOrd + Copy,
{
    todo!("so sánh a > b thì trả a, ngược lại trả b; Copy để không di chuyển giá trị")
}

/// Bài 1.5: hợp nhất hai slice thành Vec, phần tử nhỏ hơn đứng trước.
///
/// Cả hai slice đều tăng dần; nếu một slice rỗng thì trả phần còn lại của slice kia.
/// Trả về `None` khi cả hai đều rỗng.
pub fn merge_sorted<T: PartialOrd + Copy>(a: &[T], b: &[T]) -> Option<Vec<T>> {
    todo!(
        "nếu a.is_empty() && b.is_empty() thì trả None; dùng hai con trỏ i, j, mỗi bước so sánh a[i] <= b[j] để push phần tử nhỏ hơn"
    )
}

/// Bài 1.6: tổng các phần tử của một mảng có kích thước cố định (const generic).
///
/// Const generic `N` cho phép hàm hoạt động với mọi mảng `[i32; N]` mà không cần
/// copy mảng thành Vec.
pub fn sum_array<const N: usize>(items: [i32; N]) -> i32 {
    todo!("duyệt items.iter() rồi .sum() thành i32; mảng rỗng N = 0 trả 0")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_largest_for_different_types() {
        assert_eq!(largest(&[2, 8, 3]), Some(8));
        assert_eq!(largest(&[1.5, 4.0, 2.5]), Some(4.0));
        assert_eq!(largest(&[7]), Some(7));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn maps_pair_fields_with_a_closure() {
        let pair = Pair::new(1, 2).map_pair(|n| n * 10);
        assert_eq!(
            pair,
            Pair {
                first: 10,
                second: 20
            }
        );
        let names = Pair::new("an", "binh").map_pair(|s| s.len());
        assert_eq!(
            names,
            Pair {
                first: 2,
                second: 4
            }
        );
    }

    #[test]
    fn merges_two_pairs_field_by_field() {
        let a = Pair::new(1, 5);
        let b = Pair::new(2, 3);
        let merged = a.merge(b, |x, y| x + y);
        assert_eq!(merged, (3, 8));

        let words = Pair::new("a", "z").merge(Pair::new("m", "b"), |x, y| {
            if x < y {
                x
            } else {
                y
            }
        });
        assert_eq!(words, ("a", "b"));
    }

    #[test]
    fn returns_larger_of_two_values() {
        assert_eq!(max_of(3, 9), 9);
        assert_eq!(max_of(-1, -5), -1);
        assert_eq!(max_of('a', 'c'), 'c');
        assert_eq!(max_of(2.5, 2.5), 2.5);
    }

    #[test]
    fn merges_two_sorted_slices() {
        assert_eq!(merge_sorted(&[1, 3, 5], &[2, 4, 6]), Some(vec![1, 2, 3, 4, 5, 6]));
        assert_eq!(merge_sorted(&[1, 2, 3], &[]), Some(vec![1, 2, 3]));
        assert_eq!(merge_sorted(&[], &[4, 5]), Some(vec![4, 5]));
        assert_eq!(merge_sorted::<i32>(&[], &[]), None);
        assert_eq!(
            merge_sorted(&[-2, 0], &[-1, 3]),
            Some(vec![-2, -1, 0, 3])
        );
    }

    #[test]
    fn sums_fixed_size_arrays_with_const_generic() {
        assert_eq!(sum_array([1, 2, 3, 4]), 10);
        assert_eq!(sum_array([-5, 5]), 0);
        let empty: [i32; 0] = [];
        assert_eq!(sum_array(empty), 0);
        assert_eq!(sum_array([42]), 42);
    }
}
