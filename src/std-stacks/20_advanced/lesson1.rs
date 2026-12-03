//! Lesson 1 — Newtype pattern và type-safe đơn vị.
//!
//! Newtype bọc một kiểu khác để tạo type-safe API. Không tự ý trộn các đại lượng
//! khác đơn vị dù chúng cùng lưu dưới dạng số nguyên.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meters(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kilometers(u32);

impl Meters {
    pub fn new(value: u32) -> Self {
        Self(value)
    }

    pub fn value(self) -> u32 {
        self.0
    }
}

impl Kilometers {
    pub fn new(value: u32) -> Self {
        Self(value)
    }

    pub fn value(self) -> u32 {
        self.0
    }
}

/// Bài 1.1: đổi kilometer sang meter.
pub fn to_meters(distance: Kilometers) -> Meters {
    todo!("Nhân giá trị Kilometers với 1000 rồi bọc trong Meters::new")
}

/// Bài 1.2: cộng hai khoảng cách cùng đơn vị; kết quả là Meters.
///
/// Newtype giúp tránh cộng nhầm Meters với Kilometers — compiler sẽ từ chối.
pub fn add_meters(a: Meters, b: Meters) -> Meters {
    todo!("Lấy .value() của hai Meters, cộng lại rồi bọc trong Meters::new")
}

/// Bài 1.3: đổi một số met về kilometer, làm tròn xuống (chia nguyên).
pub fn to_kilometers(distance: Meters) -> Kilometers {
    todo!("Lấy .value() của Meters chia 1000 rồi bọc trong Kilometers::new")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_unit_newtypes() {
        assert_eq!(to_meters(Kilometers::new(3)), Meters::new(3_000));
        assert_eq!(to_meters(Kilometers::new(0)).value(), 0);
    }

    #[test]
    fn adds_same_unit_distances() {
        assert_eq!(add_meters(Meters::new(150), Meters::new(50)), Meters::new(200));
        assert_eq!(add_meters(Meters::new(0), Meters::new(0)).value(), 0);
    }

    #[test]
    fn converts_meters_back_to_kilometers_rounding_down() {
        assert_eq!(to_kilometers(Meters::new(2_500)), Kilometers::new(2));
        assert_eq!(to_kilometers(Meters::new(1_000)), Kilometers::new(1));
        assert_eq!(to_kilometers(Meters::new(999)).value(), 0);
    }
}
