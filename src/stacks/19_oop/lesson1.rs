//! Lesson 1 — Trait objects, dynamic dispatch và method mặc định.
//!
//! `dyn Draw` cho phép một collection chứa các kiểu khác nhau cùng implement trait.
//! Trait có thể cung cấp method mặc định; kiểu implement chỉ cần override khi muốn
//! hành vi khác. Gọi qua trait object là dynamic dispatch.

pub trait Draw {
    fn draw(&self) -> String;

    /// Method mặc định: mô tả kiểu component; mặc định là tên đơn giản.
    fn describe(&self) -> String {
        String::from("component")
    }
}

pub struct Button {
    pub label: String,
}

impl Draw for Button {
    fn draw(&self) -> String {
        todo!("Trả nội dung button theo dạng [label]")
    }

    fn describe(&self) -> String {
        todo!("Override để trả chuỗi button: <label>")
    }
}

pub struct Text {
    pub content: String,
}

impl Draw for Text {
    fn draw(&self) -> String {
        todo!("Trả nguyên nội dung text")
    }
}

pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    /// Bài 1.1: render tất cả component theo thứ tự.
    pub fn render(&self) -> Vec<String> {
        todo!("Gọi draw qua trait object và thu kết quả")
    }

    /// Bài 1.2: mô tả từng component bằng method mặc định/đã override.
    pub fn describe_all(&self) -> Vec<String> {
        todo!("Duyệt components rồi gọi describe() qua trait object")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_screen() -> Screen {
        Screen {
            components: vec![
                Box::new(Button {
                    label: String::from("Save"),
                }),
                Box::new(Text {
                    content: String::from("Ready"),
                }),
            ],
        }
    }

    #[test]
    fn renders_different_implementations_in_order() {
        let screen = sample_screen();
        assert_eq!(screen.render(), vec!["[Save]", "Ready"]);
    }

    #[test]
    fn renders_empty_screen() {
        assert!(Screen { components: vec![] }.render().is_empty());
    }

    #[test]
    fn dispatches_default_and_overridden_describe() {
        let screen = sample_screen();
        assert_eq!(screen.describe_all(), vec!["button: Save", "component"]);
    }
}
