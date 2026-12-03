# Rust Book + std practice workbook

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
| `21_std_fmt` | `Display`, `Debug`, `format!`, `write!` | [`std::fmt`](https://doc.rust-lang.org/std/fmt/) |
| `22_std_io` | `Read`, `BufRead`, `Write`, `ErrorKind` | [`std::io`](https://doc.rust-lang.org/std/io/) |
| `23_std_fs` | đọc/ghi file, thư mục, metadata | [`std::fs`](https://doc.rust-lang.org/std/fs/) |
| `24_std_env` | biến môi trường, tham số chương trình | [`std::env`](https://doc.rust-lang.org/std/env/) |
| `25_std_time` | `Duration`, `Instant`, `SystemTime` | [`std::time`](https://doc.rust-lang.org/std/time/) |
| `26_std_path` | `Path`, `PathBuf`, join, extension | [`std::path`](https://doc.rust-lang.org/std/path/) |
| `27_std_convert` | `From`/`Into`, `TryFrom`, `FromStr` | [`std::convert`](https://doc.rust-lang.org/std/convert/) |
| `28_std_cmp` | `Ordering`, sort, `clamp`, custom `Ord` | [`std::cmp`](https://doc.rust-lang.org/std/cmp/) |

Tham khảo: [The Rust Programming Language](https://doc.rust-lang.org/book/) và
[Rust std docs](https://doc.rust-lang.org/std/).

Module Rust tương ứng với thư mục này tên là `std_stacks` (dấu `-` không hợp lệ
trong tên module), nên đường dẫn test có dạng `std_stacks::std_fmt::lesson1`.

## Cách làm bài

1. Mở lesson và đọc mô tả, ví dụ, yêu cầu.
2. Thay từng `todo!()` bằng code của bạn.
3. Chạy riêng một lesson, ví dụ `cargo test std_stacks::pv::lesson1`.
4. Khi hoàn thành nhiều bài, chạy `cargo test`.

Các bài được để ở dạng TODO nên test tương ứng sẽ panic trước khi bạn làm xong.
Một số warning `unused variable` cũng là bình thường với lời giải chưa viết.
