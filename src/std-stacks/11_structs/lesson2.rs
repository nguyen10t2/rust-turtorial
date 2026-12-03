//! Lesson 2 — Phương thức, hàm tạo và method chaining (kiểu builder).
//!
//! Phương thức nhận `&self` (chỉ đọc), `&mut self` (sửa) hoặc `self` (tiêu thụ).
//! Constructor trả `Self`. Khi phương thức nhận `self` và trả `Self`, ta có thể
//! nối lệnh gọi liên tiếp: `Playlist::new("x").add(3).like()` tạo giá trị mới
//! ở mỗi bước (kiểu builder "tiêu thụ").

#[derive(Debug, PartialEq, Eq)]
pub struct Playlist {
    name: String,
    tracks: u32,
    liked: bool,
}

impl Playlist {
    /// Bài 2.1: tạo playlist rỗng, chưa được thích.
    pub fn new(name: &str) -> Self {
        todo!("trả Self {{ name: name.to_string(), tracks: 0, liked: false }}")
    }

    /// Bài 2.2: trả về bản sao đã thêm `n` bài hát (builder, nối tiếp được).
    pub fn add(mut self, n: u32) -> Self {
        todo!("cộng n vào self.tracks rồi trả self (dòng cuối viết `self`)")
    }

    /// Bài 2.3: trả về bản sao đã đánh dấu thích (builder, nối tiếp được).
    pub fn like(mut self) -> Self {
        todo!("đặt self.liked = true rồi trả self")
    }

    /// Bài 2.4: đổi tên tại chỗ bằng `&mut self`.
    pub fn rename(&mut self, name: &str) {
        todo!("gán self.name = name.to_string()")
    }

    /// Bài 2.5: mô tả playlist dạng `"name (tracks)"`, thêm `" *"` nếu đã thích.
    pub fn summary(&self) -> String {
        todo!(
            "dùng format!: nếu self.liked thì format!(\"{{}} ({{}}) *\", self.name, self.tracks) \
             ngược lại format!(\"{{}} ({{}})\", self.name, self.tracks)"
        )
    }

    /// Bài 2.6: tiêu thụ playlist, trả về cặp (tên, số bài).
    pub fn into_parts(self) -> (String, u32) {
        todo!("trả (self.name, self.tracks)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_starts_empty_and_unliked() {
        let pl = Playlist::new("Focus");
        assert_eq!(pl.summary(), "Focus (0)");
        assert_eq!(pl.into_parts(), ("Focus".to_string(), 0));
    }

    #[test]
    fn builder_methods_can_be_chained() {
        let pl = Playlist::new("Mix").add(5).like().add(2);
        assert_eq!(pl.summary(), "Mix (7) *");
    }

    #[test]
    fn like_is_idempotent_and_add_accumulates() {
        let pl = Playlist::new("Chill").add(1).like().like().add(3);
        assert_eq!(pl.summary(), "Chill (4) *");
    }

    #[test]
    fn rename_uses_mutable_receiver() {
        let mut pl = Playlist::new("Old");
        pl.rename("New");
        assert_eq!(pl.summary(), "New (0)");
    }

    #[test]
    fn handles_empty_name_edge() {
        let pl = Playlist::new("").add(0);
        assert_eq!(pl.summary(), " (0)");
    }
}