//! Lesson 2 — State pattern bằng enum.
//!
//! Một bài đăng chỉ lộ nội dung sau khi được duyệt. Enum làm các trạng thái hợp lệ
//! tường minh, còn methods kiểm soát chuyển trạng thái.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Draft,
    Review,
    Published,
}

pub struct Post {
    state: State,
    content: String,
}

impl Post {
    pub fn new() -> Self {
        todo!("Tạo bài đăng ở trạng thái Draft")
    }

    /// Bài 2.1: chỉ nhận thêm text ở Draft.
    pub fn add_text(&mut self, text: &str) {
        todo!("Chỉ append khi bài còn Draft")
    }

    /// Bài 2.2: chuyển Draft sang Review; trạng thái khác không đổi.
    pub fn request_review(&mut self) {
        todo!("Chuyển trạng thái theo quy tắc")
    }

    /// Bài 2.3: chuyển Review sang Published; các trạng thái khác không đổi.
    pub fn approve(&mut self) {
        todo!("Chuyển trạng thái theo quy tắc")
    }

    /// Bài 2.4: từ chối bài đang Review, đưa về Draft; trạng thái khác không đổi.
    pub fn reject(&mut self) {
        todo!("Chỉ Review mới về Draft, các trạng thái khác giữ nguyên")
    }

    /// Chỉ trả nội dung khi Published.
    pub fn content(&self) -> &str {
        todo!("Ẩn nội dung ở Draft và Review")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_is_hidden_until_published() {
        let mut post = Post::new();
        post.add_text("Rust Book");
        assert_eq!(post.content(), "");
        post.request_review();
        assert_eq!(post.content(), "");
        post.approve();
        assert_eq!(post.content(), "Rust Book");
    }

    #[test]
    fn invalid_transitions_do_not_publish() {
        let mut post = Post::new();
        post.approve();
        assert_eq!(post.content(), "");
    }

    #[test]
    fn reject_returns_review_to_draft() {
        let mut post = Post::new();
        post.add_text("Draft only");
        post.request_review();
        post.reject();
        // Về Draft nên vẫn thêm được text và nội dung vẫn ẩn.
        post.add_text(" more");
        assert_eq!(post.content(), "");
        post.request_review();
        post.approve();
        assert_eq!(post.content(), "Draft only more");
    }
}
