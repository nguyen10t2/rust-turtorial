# Crate practice workbook

Workbook nhỏ để luyện các crate phổ biến trong hệ sinh thái Rust. Mỗi thư mục là
một chủ đề với 4–6 lesson; mỗi `lessonN.rs` có mô tả, `todo!()` và test.

Thư mục là `src/crate-stacks`, nhưng module Rust tương ứng tên `crate_stacks`
(dấu `-` không hợp lệ trong tên module).

## Nên học gì trước?

Thứ tự dưới đây ưu tiên theo mức dùng thực tế, không theo độ khó:

| Ưu tiên | Crate | Vì sao nên học |
|---|---|---|
| 1 | `serde`, `serde_json` | Gần như mọi project thật đều dùng để đọc/ghi JSON, config, API |
| 1 | `anyhow`, `thiserror` | Quản lý lỗi gọn: `thiserror` cho thư viện, `anyhow` cho ứng dụng |
| 1 | `regex` | Xử lý và kiểm tra text; API nhỏ nhưng dùng rất nhiều |
| 1 | `clap` | Viết CLI chuyên nghiệp, có `--help`, validate, subcommand |
| 2 | `itertools` | Giảm code lặp khi làm việc với iterator |
| 2 | `rand` | Random, chọn mẫu, xáo trộn, test có seed cố định |
| 2 | `chrono` | Ngày giờ, parse/format, timezone, timestamp |
| 2 | `uuid` | ID duy nhất cho record, request, session |
| 3 | `rayon` | Song song hoá vòng lặp với thay đổi code rất nhỏ |
| 3 | `tokio` | Async runtime phổ biến nhất; có module riêng trong workbook này |
| 3 | `tracing` | Log có cấu trúc; nên học sau khi quen `log`/`println!` |
| 4 | `reqwest`, `axum` | HTTP client/server; học sau khi vững async |
| 4 | `sqlx`, `diesel` | Database; chọn một theo nhu cầu |
| 4 | `proptest`, `criterion` | Property testing và benchmark khi project đã ổn định |

## Nội dung đã có

| Folder | Crate | Nội dung |
|---|---|---|
| `01_serde` | `serde`, `serde_json` | derive, JSON, default, enum tag, `Value`, `json!`, `rename_all`, `flatten`, `skip`, byte API, JSON Pointer |
| `02_errors` | `thiserror`, `anyhow` | error enum, `#[from]`, `#[source]`, source chain, context, `bail!`, `ensure!`, downcast |
| `03_regex` | `regex` | match, capture group, replace, tách text, `RegexBuilder`, `RegexSet`, split, escape |
| `04_itertools` | `itertools` | `tuple_windows`, `unique`, `counts`, `chunk_by`, `join`, combinations, permutations, merge, group map |
| `05_rand` | `rand` | `random_range`, chọn mẫu, shuffle, seed, `Alphanumeric`, weighted choice, `sample_array`, `fill` |
| `06_chrono` | `chrono` | `NaiveDate`, `NaiveDateTime`, `Duration`, `DateTime<Utc>`, timezone, RFC 3339, timestamp, `Months`, `Days`, tuần ISO, mili giây |
| `07_uuid` | `uuid` | v4, v5, v7, parse, dạng ngắn, URN, u128, bytes, serde |
| `08_rayon` | `rayon` | `par_iter`, map/filter/sum, `par_sort`, `par_chunks`, `reduce`, `par_bridge`, `find_any`, `par_windows`, `par_lines`, `try_reduce`, `scope`, `join`, thread pool |
| `09_clap` | `clap` | `Parser`, option, positional, subcommand, `ValueEnum`, `value_parser`, `Args` flatten, conflicts |
| `10_tokio` | `tokio` | `spawn`, `JoinHandle`, `mpsc`, `oneshot`, timeout, `Mutex`, `RwLock`, `Semaphore`, `JoinSet`, `join!`, `select!`, `block_on`, `broadcast`, `watch`, `Notify`, `Barrier` |

## Cách làm bài

Mỗi chủ đề có 4–6 lesson, tổng cộng 46 lesson và 183 test. Thứ tự gợi ý trong một
chủ đề: lesson1 → lesson2 → lesson3 → lesson4.

1. Đọc mô tả và test ở cuối mỗi lesson.
2. Thay `todo!()` bằng code của bạn.
3. Chạy riêng một lesson:

```bash
cargo test crate_stacks::serde::lesson1
cargo test crate_stacks::clap::lesson2
```

4. Chạy toàn bộ crate-stacks:

```bash
cargo test crate_stacks::
```

Các bài để ở dạng TODO nên test sẽ panic trước khi hoàn thành. Nếu chỉ muốn
kiểm tra code biên dịch:

```bash
cargo test --no-run
```

## Gợi ý học hiệu quả

- Học `serde` + xử lý lỗi trước: hai nhóm này xuất hiện trong hầu hết code thật.
- Với mỗi crate, đọc thêm docs của hàm mình dùng, đừng chỉ đọc lời giải.
- Khi đã quen, thử ghép crate: ví dụ `clap` + `serde` + `anyhow` cho một CLI đọc
  config JSON, hoặc `rayon` + `itertools` để xử lý dữ liệu lớn.
- Không cần học hết mọi crate cùng lúc. Chọn crate theo project đang làm sẽ nhớ
  lâu hơn.

## Tham khảo

- [serde](https://serde.rs/)
- [anyhow](https://docs.rs/anyhow)
- [thiserror](https://docs.rs/thiserror)
- [regex](https://docs.rs/regex)
- [itertools](https://docs.rs/itertools)
- [rand](https://docs.rs/rand)
- [chrono](https://docs.rs/chrono)
- [uuid](https://docs.rs/uuid)
- [rayon](https://docs.rs/rayon)
- [clap](https://docs.rs/clap)
