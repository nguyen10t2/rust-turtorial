//! Lesson 1 — Struct dữ liệu và `impl` (hành vi gắn với kiểu).
//!
//! Struct gom dữ liệu liên quan thành một kiểu mới. Khối `impl` định nghĩa các
//! phương thức đọc (`&self`), sửa (`&mut self`) và hàm tạo (`Self`) thao tác trên struct.

#[derive(Debug, PartialEq, Eq)]
pub struct Rect {
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// Bài 1.1: hàm tạo hình chữ nhật từ hai cạnh.
    pub fn new(width: u32, height: u32) -> Self {
        todo!("trả Self {{ width, height }} — dùng trực tiếp tham số cùng tên")
    }

    /// Bài 1.2: diện tích.
    pub fn area(&self) -> u32 {
        todo!("trả self.width * self.height")
    }

    /// Bài 1.3: chu vi.
    pub fn perimeter(&self) -> u32 {
        todo!("trả 2 * (self.width + self.height)")
    }

    /// Bài 1.4: hình chữ nhật (neo gốc tọa độ) có chứa điểm `(x, y)` không.
    ///
    /// Điểm nằm trên biên thì KHÔNG tính là nằm trong.
    pub fn contains(&self, x: u32, y: u32) -> bool {
        todo!(
            "trả x < self.width && y < self.height (so sánh nghiêm ngặt, biên là false)"
        )
    }

    /// Bài 1.5: phóng to cả hai cạnh theo hệ số `factor`.
    pub fn scale(&mut self, factor: u32) {
        todo!("nhân self.width và self.height với factor (dùng *=)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructor_keeps_given_sides() {
        assert_eq!(Rect::new(3, 4), Rect { width: 3, height: 4 });
    }

    #[test]
    fn area_multiplies_sides() {
        assert_eq!(Rect::new(3, 4).area(), 12);
        assert_eq!(Rect::new(0, 9).area(), 0);
        assert_eq!(Rect::new(7, 7).area(), 49);
    }

    #[test]
    fn perimeter_adds_all_sides() {
        assert_eq!(Rect::new(3, 4).perimeter(), 14);
        assert_eq!(Rect::new(0, 5).perimeter(), 10);
        assert_eq!(Rect::new(1, 1).perimeter(), 4);
    }

    #[test]
    fn contains_excludes_boundary() {
        let r = Rect::new(4, 3);
        assert!(r.contains(0, 0));
        assert!(r.contains(3, 2));
        assert!(!r.contains(4, 2), "x trên biên phải là false");
        assert!(!r.contains(2, 3), "y trên biên phải là false");
        assert!(!r.contains(5, 9));
    }

    #[test]
    fn scale_grows_both_sides() {
        let mut r = Rect::new(2, 5);
        r.scale(3);
        assert_eq!(r, Rect { width: 6, height: 15 });

        let mut unit = Rect::new(1, 1);
        unit.scale(1);
        assert_eq!(unit, Rect { width: 1, height: 1 });
    }
}