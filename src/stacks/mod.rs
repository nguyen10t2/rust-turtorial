#![allow(unused)]

//! Lộ trình học Rust chia theo chủ đề và lesson.
//!
//! Thứ tự gợi ý: `pv` → `string` → `collection` → `ownership` → `enums`
//! → `option`/`result` → `trait` → `generics` → `stack`.
//!
//! Mỗi `lessonN.rs` có đề bài, ví dụ và test. Làm từng lesson rồi chạy, ví dụ:
//! `cargo test stacks::pv::lesson1` hoặc toàn bộ bằng `cargo test`.
//!
//! Stack/heap chỉ là mô hình học tập; vị trí vật lý của giá trị có thể phụ thuộc
//! compiler. Tập trung vào kiểu dữ liệu, ownership và borrowing.

#[path = "20_advanced/mod.rs"]
pub mod advanced;
#[path = "17_async/mod.rs"]
pub mod asynchronous;
#[path = "03_collection/mod.rs"]
pub mod collection;
#[path = "16_concurrency/mod.rs"]
pub mod concurrency;
#[path = "05_enums/mod.rs"]
pub mod enums;
#[path = "13_functional/mod.rs"]
pub mod functional;
#[path = "09_generics/mod.rs"]
pub mod generics;
#[path = "18_io_project/mod.rs"]
pub mod io_project;
#[path = "19_oop/mod.rs"]
pub mod oop;
#[path = "06_option/mod.rs"]
pub mod option;
#[path = "04_ownership/mod.rs"]
pub mod ownership;
#[path = "12_patterns/mod.rs"]
pub mod patterns;
#[path = "01_pv/mod.rs"]
pub mod pv;
#[path = "07_result/mod.rs"]
pub mod result;
#[path = "15_smart_pointers/mod.rs"]
pub mod smart_pointers;
#[path = "10_stack/mod.rs"]
pub mod stack;
#[path = "02_string/mod.rs"]
pub mod string;
#[path = "11_structs/mod.rs"]
pub mod structs;
#[path = "14_testing/mod.rs"]
pub mod testing;
#[path = "08_trait/mod.rs"]
pub mod r#trait;
