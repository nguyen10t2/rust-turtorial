# Rust Book practice workbook

Các folder được đánh số theo thứ tự học gợi ý; mỗi `lessonN.rs` là một bài độc lập,
có mô tả, hàm/type cần hoàn thiện (`todo!`) và test ở cuối file. Các lesson bổ sung
mở rộng dần sang những chủ đề sau trong Rust Book.

## Lộ trình

| Folder | Chủ đề | Rust Book |
|---|---|---|
| `01_pv` | biến, số nguyên/thực, bool, tuple, hàm, control flow | Ch. 3 |
| `02_string` | `String`, `&str`, UTF-8, ký tự | Ch. 4, 8 |
| `03_collection` | array, slice, `Vec`, `char`, iterator, `HashMap` | Ch. 8, 13 |
| `04_ownership` | move, borrow, reference, lifetime | Ch. 4, 10 |
| `05_enums` / `06_option` | enum, `match`, `Option` | Ch. 6 |
| `07_result` | `Result`, lỗi và `?` | Ch. 9 |
| `08_trait` / `09_generics` | trait, generics, trait bounds | Ch. 10 |
| `10_stack` | stack generic, dấu ngoặc, biểu thức hậu tố | Bài tập tổng hợp |
| `11_structs` | struct, method, associated function | Ch. 5 |
| `12_patterns` | destructuring, match guard, `if let` | Ch. 19 |
| `13_functional` | closure, iterator, custom `Iterator` | Ch. 13 |
| `14_testing` | unit test, assertion, panic test | Ch. 11 |
| `15_smart_pointers` | `Box`, `Rc`, `RefCell`, `Drop` | Ch. 15 |
| `16_concurrency` | thread, channel, `Arc<Mutex<T>>` | Ch. 16 |
| `17_async` | future, `async`/`await`, phối hợp tác vụ | Ch. 17 |
| `18_io_project` | tìm kiếm text, config và parsing input | Ch. 12 |
| `19_oop` | trait object, dynamic dispatch, state | Ch. 18 |
| `20_advanced` | newtype, associated type, macro | Ch. 20 |

Tham khảo: [The Rust Programming Language](https://doc.rust-lang.org/book/).

## Cách làm bài

1. Mở lesson và đọc mô tả, ví dụ, yêu cầu.
2. Thay từng `todo!()` bằng code của bạn.
3. Chạy riêng một lesson, ví dụ `cargo test stacks::pv::lesson1`.
4. Khi hoàn thành nhiều bài, chạy `cargo test`.

Các bài được để ở dạng TODO nên test tương ứng sẽ panic trước khi bạn làm xong.
Một số warning `unused variable` cũng là bình thường với lời giải chưa viết.
