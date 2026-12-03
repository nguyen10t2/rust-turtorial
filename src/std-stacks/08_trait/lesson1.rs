//! Lesson 1 — `Copy`.
//!
//! `Copy` sao chép giá trị ngầm khi gán. Chỉ phù hợp với kiểu có thể copy đơn giản;
//! kiểu sở hữu vùng nhớ như `String` không implement `Copy`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Bài 1.1: trả về hai bản sao bằng nhau của Point.
pub fn duplicate(point: Point) -> (Point, Point) {
    todo!("trả về tuple (point, point) — Point là Copy nên có thể dùng lại giá trị")
}

/// Bài 1.2: khoảng cách Manhattan giữa hai điểm; trả đồng thời điểm có x lớn hơn.
pub fn manhattan_and_righter(a: Point, b: Point) -> (u32, Point) {
    todo!("dx = (a.x - b.x).abs(), dy = (a.y - b.y).abs(); dùng a, b thoải mái vì Copy, rồi trả (dx+dy, điểm có x lớn hơn)")
}

/// Bài 1.3: tổng hoành độ của mọi điểm; nhận theo giá trị để chứng tỏ Copy không "ăn" dữ liệu.
pub fn sum_x(points: Vec<Point>) -> i32 {
    todo!("points.into_iter().map(|p| p.x).sum() — mỗi Point là Copy nên không cần clone")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_value_remains_usable() {
        let original = Point { x: 3, y: 8 };
        let copied = original;
        assert_eq!(original, copied);
        assert_eq!(original.x, 3);
    }

    #[test]
    fn duplicates_point() {
        let point = Point { x: -2, y: 5 };
        assert_eq!(duplicate(point), (point, point));
    }

    #[test]
    fn computes_manhattan_distance_and_righter_point() {
        let a = Point { x: 1, y: 2 };
        let b = Point { x: 4, y: 6 };
        assert_eq!(manhattan_and_righter(a, b), (7, b));
        assert_eq!(manhattan_and_righter(b, a), (7, b));
        assert_eq!(
            manhattan_and_righter(Point { x: 0, y: 0 }, Point { x: 0, y: 0 }),
            (0, Point { x: 0, y: 0 })
        );
    }

    #[test]
    fn sums_x_coordinates() {
        let points = vec![
            Point { x: 1, y: 9 },
            Point { x: -3, y: 0 },
            Point { x: 5, y: 7 },
        ];
        assert_eq!(sum_x(points), 3);
        assert_eq!(sum_x(vec![]), 0);
    }
}
