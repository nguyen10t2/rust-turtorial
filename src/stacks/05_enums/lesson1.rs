//! Lesson 1 — Enum và `match`.
//!
//! Enum mô hình hóa một tập giá trị có biến thể rõ ràng; `match` cần xử lý đủ
//! các biến thể (hoặc dùng wildcard có chủ ý). Biến thể có thể mang dữ liệu
//! dạng struct (`Square { side }`) hoặc tuple (`Circle(u32)`).

#[derive(Debug, PartialEq, Eq)]
pub enum Shape {
    Square { side: u32 },
    Rectangle { width: u32, height: u32 },
    Circle(u32),
}

/// Bài 1.1: tính diện tích cho từng biến thể Shape.
pub fn area(shape: &Shape) -> u32 {
    todo!("match từng biến thể: Square nhân side cho chính nó, Rectangle nhân width với height, Circle(r) nhân r cho r")
}

/// Bài 1.2: tính chu vi, dùng `std::f64::consts::PI` và làm tròn thành u32 với `as`.
pub fn perimeter(shape: &Shape) -> u32 {
    todo!("match đủ 3 biến thể: Square nhân 4*side, Rectangle nhân 2*(width+height), Circle tính 2*PI*r rồi cast về u32")
}

/// Bài 1.3: kiểm tra hình có "tròn" không — Circle bất kỳ hoặc Square có side==width.
pub fn is_round(shape: &Shape) -> bool {
    todo!("dùng match guard: match shape {{ Shape::Circle(_) => true, Shape::Square {{ side }} if *side == 0 => true, _ => false }}")
}

/// Bài 1.4: trả hình có diện tích lớn nhất, hoặc None nếu slice rỗng.
pub fn largest(shapes: &[Shape]) -> Option<&Shape> {
    todo!("iter() kèm map(area) rồi max_by_key; nhớ trả về &Shape gốc chứ không phải u32")
}

/// Bài 1.5: mô tả hình bằng if let — chỉ Circle mới có mô tả riêng.
pub fn describe(shape: &Shape) -> String {
    todo!("if let Shape::Circle(r) = shape thì trả \"circle\", ngược lại trả \"polygon\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_each_shape_variant() {
        assert_eq!(area(&Shape::Square { side: 4 }), 16);
        assert_eq!(
            area(&Shape::Rectangle {
                width: 3,
                height: 5
            }),
            15
        );
        assert_eq!(area(&Shape::Circle(3)), 9);
    }

    #[test]
    fn computes_perimeter_for_all_variants() {
        assert_eq!(perimeter(&Shape::Square { side: 5 }), 20);
        assert_eq!(
            perimeter(&Shape::Rectangle {
                width: 2,
                height: 7
            }),
            18
        );
        assert_eq!(perimeter(&Shape::Circle(1)), 6);
    }

    #[test]
    fn detects_round_shapes_with_guard() {
        assert!(is_round(&Shape::Circle(2)));
        assert!(is_round(&Shape::Square { side: 0 }));
        assert!(!is_round(&Shape::Square { side: 3 }));
        assert!(!is_round(&Shape::Rectangle {
            width: 2,
            height: 3
        }));
    }

    #[test]
    fn picks_largest_shape_or_none() {
        let shapes = vec![
            Shape::Square { side: 2 },
            Shape::Rectangle {
                width: 3,
                height: 4,
            },
            Shape::Circle(5),
        ];
        assert_eq!(largest(&shapes), Some(&Shape::Circle(5)));
        assert_eq!(largest(&[]), None);
    }

    #[test]
    fn describes_circle_differently() {
        assert_eq!(describe(&Shape::Circle(1)), "circle");
        assert_eq!(describe(&Shape::Square { side: 1 }), "polygon");
    }
}
