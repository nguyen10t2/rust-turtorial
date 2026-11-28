//! Lesson 1 — Ownership và move.
//!
//! Khi truyền `String` vào hàm theo giá trị, ownership được move. Trả String từ
//! hàm có thể chuyển ownership về caller; một giá trị sở hữu (owned) có thể bị
//! sửa đổi tại chỗ trước khi trả về.

/// Bài 1.1: nhận ownership và trả độ dài theo byte.
pub fn owned_len(value: String) -> usize {
    todo!("nhận ownership của value rồi trả độ dài byte bằng value.len()")
}

/// Bài 1.2: trả lại String cùng độ dài byte để caller tiếp tục sở hữu nó.
pub fn return_with_len(value: String) -> (String, usize) {
    todo!("lấy độ dài byte của value trước, rồi trả tuple (value, len) để chuyển lại ownership")
}

/// Bài 1.3: nhận ownership, chuyển thành chữ IN HOA và thêm `!`, rồi trả về.
/// Ví dụ `take_and_shout("rust")` cho `RUST!`.
pub fn take_and_shout(mut word: String) -> String {
    todo!("nhận ownership của word; chuyển chữ hoa tại chỗ rồi nối thêm !; trả word")
}

/// Bài 1.4: đổi chỗ ownership của hai String và trả về theo thứ tự ngược.
pub fn swap_strings(a: String, b: String) -> (String, String) {
    todo!("đổi chỗ a và b bằng std::mem::swap hoặc một biến tạm; trả theo thứ tự ngược")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumes_owned_string() {
        assert_eq!(owned_len(String::from("Rust")), 4);
        assert_eq!(owned_len(String::from("chào")), 5);
    }

    #[test]
    fn returns_ownership_to_caller() {
        let (text, len) = return_with_len(String::from("hello"));
        assert_eq!(text, "hello");
        assert_eq!(len, 5);
    }

    #[test]
    fn shouts_owned_word() {
        assert_eq!(take_and_shout(String::from("rust")), "RUST!");
        assert_eq!(take_and_shout(String::from("chào")), "CHÀO!");
    }

    #[test]
    fn swaps_ownership_of_two_strings() {
        let (x, y) = swap_strings(String::from("first"), String::from("second"));
        assert_eq!(x, "second");
        assert_eq!(y, "first");
    }
}