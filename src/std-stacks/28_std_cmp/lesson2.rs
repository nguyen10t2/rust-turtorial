//! Lesson 2 — tự định nghĩa thứ tự bằng `Ord`/`PartialOrd`.

use std::cmp::Ordering;

/// Phiên bản theo thứ tự major → minor → patch.
///
/// `derive(Ord)` so sánh lần lượt từng trường theo thứ tự khai báo, đúng với quy
/// ước phiên bản. `PartialOrd` và `Eq` cũng cần có để dùng `sort`/`max`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    /// Bài 2.0: tạo phiên bản.
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        todo!("trả Version {{ major, minor, patch }}")
    }
}

/// Bài 2.1: trả phiên bản lớn nhất; danh sách rỗng trả `None`.
pub fn latest(versions: &[Version]) -> Option<&Version> {
    todo!("dùng versions.iter().max()")
}

/// Bài 2.2: sắp xếp danh sách phiên bản tăng dần.
pub fn sort_versions(versions: &mut [Version]) {
    todo!("dùng versions.sort()")
}

/// Bài 2.3: hai phiên bản tương thích khi cùng `major` và `candidate` không cũ hơn `required`.
pub fn is_compatible(required: &Version, candidate: &Version) -> bool {
    todo!("trả required.major == candidate.major && candidate >= required")
}

/// Bài 2.4: so sánh tường minh, trả `Ordering` theo thứ tự phiên bản.
pub fn compare(left: &Version, right: &Version) -> Ordering {
    todo!("dùng left.cmp(right)")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(major: u32, minor: u32, patch: u32) -> Version {
        Version {
            major,
            minor,
            patch,
        }
    }

    #[test]
    fn constructs_versions() {
        assert_eq!(Version::new(1, 2, 3), v(1, 2, 3));
    }

    #[test]
    fn orders_versions_lexicographically() {
        assert!(v(1, 0, 0) < v(1, 0, 1));
        assert!(v(1, 9, 9) < v(2, 0, 0));
        assert_eq!(compare(&v(1, 2, 3), &v(1, 2, 3)), Ordering::Equal);
        assert_eq!(compare(&v(2, 0, 0), &v(1, 9, 9)), Ordering::Greater);
    }

    #[test]
    fn finds_latest_version() {
        let versions = [v(1, 2, 0), v(2, 0, 1), v(2, 0, 0)];
        assert_eq!(latest(&versions), Some(&v(2, 0, 1)));
        assert_eq!(latest(&[]), None);
    }

    #[test]
    fn sorts_versions_ascending() {
        let mut versions = [v(2, 0, 0), v(1, 10, 0), v(1, 2, 9)];
        sort_versions(&mut versions);
        assert_eq!(versions, [v(1, 2, 9), v(1, 10, 0), v(2, 0, 0)]);
    }

    #[test]
    fn checks_major_compatibility() {
        assert!(is_compatible(&v(1, 2, 0), &v(1, 2, 0)));
        assert!(is_compatible(&v(1, 2, 0), &v(1, 3, 0)));
        assert!(!is_compatible(&v(1, 3, 0), &v(1, 2, 9)));
        assert!(!is_compatible(&v(1, 2, 0), &v(2, 0, 0)));
    }
}
