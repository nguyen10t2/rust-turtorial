//! Lesson 1 — Closure và ba trait `Fn`/`FnMut`/`FnOnce`.
//!
//! Closure bắt giá trị từ môi trường xung quanh theo một trong ba cách: mượn
//! bất biến (`Fn`), mượn mutable (`FnMut`) hoặc tiêu thụ giá trị (`FnOnce`).
//! Trả một closure về cần bọc trong `Box<dyn Fn>` vì kích thước không biết trước.

/// Bài 1.1: tiêu thụ một giá trị sở hữu bằng closure `FnOnce`.
///
/// Closure nhận `value` theo giá trị nên có thể "ăn" nó; sau khi gọi, `value`
/// không còn dùng được bên ngoài nữa.
pub fn consume_with<T, U, F>(value: T, operation: F) -> U
where
    F: FnOnce(T) -> U,
{
    todo!("Gọi operation(value) — F là FnOnce nên closure được gọi đúng một lần")
}

/// Bài 1.2: tạo closure cộng thêm `offset` vào từng số.
pub fn add_offset(offset: i32) -> Box<dyn Fn(i32) -> i32> {
    todo!("Trả Box::new(move |x| x + offset) để closure sở hữu offset")
}

/// Bài 1.3: đếm closure được gọi bao nhiêu lần bằng một bộ đếm mượn mutable.
///
/// Mỗi lần gọi `f` thì tăng `counter` thêm một. Trả lại kết quả của lần gọi cuối.
pub fn count_calls(counter: &mut u32, f: impl FnMut() -> i32) -> i32 {
    todo!("*counter += 1 rồi gọi f() — F là FnMut nên cần &mut để sửa counter")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumes_owned_value_once() {
        let owned = String::from("rust");
        let length = consume_with(owned, |text: String| text.len());
        assert_eq!(length, 4);
        assert_eq!(consume_with(3, |n| n * 2), 6);
    }

    #[test]
    fn returned_closure_keeps_its_captured_offset() {
        let add_five = add_offset(5);
        assert_eq!(add_five(-5), 0);
        assert_eq!(add_five(10), 15);
    }

    #[test]
    fn counts_how_many_times_closure_runs() {
        let mut calls = 0;
        let last = count_calls(&mut calls, || 7);
        assert_eq!(last, 7);
        assert_eq!(calls, 1);
    }
}
