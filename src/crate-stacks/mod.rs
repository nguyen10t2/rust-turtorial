#![allow(unused)]

//! Các crate phổ biến trong hệ sinh thái Rust.
//!
//! Thư mục `src/crate-stacks` giữ tên có dấu `-`, nhưng module Rust tương ứng là
//! `crate_stacks` (dấu `-` không hợp lệ trong tên module). Chạy một lesson bằng:
//! `cargo test crate_stacks::serde::lesson1`.
//!
//! Mỗi chủ đề tập trung vào API được dùng nhiều nhất trong code thực tế, không
//! cố gắng bao phủ toàn bộ crate. Xem `README.md` để biết thứ tự học gợi ý và
//! những crate nên học tiếp.

#[path = "06_chrono/mod.rs"]
pub mod chrono;
#[path = "09_clap/mod.rs"]
pub mod clap;
#[path = "02_errors/mod.rs"]
pub mod errors;
#[path = "04_itertools/mod.rs"]
pub mod itertools;
#[path = "05_rand/mod.rs"]
pub mod rand;
#[path = "08_rayon/mod.rs"]
pub mod rayon;
#[path = "03_regex/mod.rs"]
pub mod regex;
#[path = "01_serde/mod.rs"]
pub mod serde;
#[path = "10_tokio/mod.rs"]
pub mod tokio;
#[path = "07_uuid/mod.rs"]
pub mod uuid;
