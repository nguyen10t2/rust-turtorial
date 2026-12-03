//! Lesson 2 — Destructuring struct và enum (kể cả lồng nhau), bỏ phần tử bằng `..`.
//!
//! Pattern có thể bóc trường khỏi struct/enum để đặt tên phần cần dùng, và xử lý
//! cả struct lồng struct. Dùng `_` hoặc `..` để bỏ qua những phần không quan tâm.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Segment {
    pub from: Point,
    pub to: Point,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Shape {
    Circle { center: Point, radius: u32 },
    Rect(Point, Point),
    Dot,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Click { x: i32, y: i32, button: u8 },
    Key(char),
    Resize,
}

/// Bài 2.1: trung điểm của đoạn thẳng — destructuring struct LỒNG nhau.
pub fn midpoint(seg: &Segment) -> Point {
    todo!(
        "match seg: Segment {{ from: Point {{ x: x1, y: y1 }}, to: Point {{ x: x2, y: y2 }} }} \
         => Point {{ x: (x1 + x2) / 2, y: (y1 + y2) / 2 }}"
    )
}

/// Bài 2.2: bán kính nếu là hình tròn; dùng `..` bỏ qua center.
pub fn radius_of(shape: &Shape) -> Option<u32> {
    todo!("match shape: Shape::Circle {{ radius, .. }} => Some(*radius), _ => None")
}

/// Bài 2.3: hai đỉnh nếu là hình chữ nhật (variant dạng tuple).
pub fn rect_corners(shape: &Shape) -> Option<(Point, Point)> {
    todo!("match shape: Shape::Rect(a, b) => Some((*a, *b)) vì Point là Copy, _ => None")
}

/// Bài 2.4: nút chuột được bấm; chỉ quan tâm button, bỏ qua x và y bằng `..`.
pub fn clicked_button(event: &Event) -> Option<u8> {
    todo!("match event: Event::Click {{ button, .. }} => Some(*button), _ => None")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_midpoint_of_nested_struct() {
        let seg = Segment {
            from: Point { x: -2, y: 4 },
            to: Point { x: 6, y: -2 },
        };
        assert_eq!(midpoint(&seg), Point { x: 2, y: 1 });
        assert_eq!(
            midpoint(&Segment {
                from: Point { x: 0, y: 0 },
                to: Point { x: 0, y: 0 },
            }),
            Point { x: 0, y: 0 }
        );
    }

    #[test]
    fn extracts_radius_only_for_circles() {
        let c = Shape::Circle {
            center: Point { x: 1, y: 2 },
            radius: 9,
        };
        assert_eq!(radius_of(&c), Some(9));
        assert_eq!(radius_of(&Shape::Dot), None);
        assert_eq!(
            radius_of(&Shape::Rect(Point { x: 0, y: 0 }, Point { x: 3, y: 3 })),
            None
        );
    }

    #[test]
    fn returns_rect_corners_only_for_rects() {
        let a = Point { x: 1, y: 1 };
        let b = Point { x: 4, y: 5 };
        assert_eq!(rect_corners(&Shape::Rect(a, b)), Some((a, b)));
        assert_eq!(rect_corners(&Shape::Dot), None);
    }

    #[test]
    fn reads_button_while_ignoring_coordinates() {
        let ev = Event::Click {
            x: -7,
            y: 99,
            button: 2,
        };
        assert_eq!(clicked_button(&ev), Some(2));
        assert_eq!(clicked_button(&Event::Key('a')), None);
        assert_eq!(clicked_button(&Event::Resize), None);
    }
}