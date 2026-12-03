//! Lesson 5 — `join!`, `select!` và `Runtime::block_on`.
//!
//! `join!` chờ tất cả future; `select!` dừng ở future đầu tiên hoàn thành.
//! `Runtime::block_on` cho phép chạy async code từ hàm đồng bộ (ví dụ `main`).

use std::future::ready;
use std::time::Duration;

use tokio::runtime::Runtime;

/// Bài 5.1: chạy hai future đồng thời bằng `tokio::join!` rồi cộng.
pub async fn join_pair(left: i32, right: i32) -> i32 {
    todo!("dùng tokio::join!(async move {{ left }}, async move {{ right }}) rồi cộng hai kết quả")
}

/// Bài 5.2: join ba future, trả tuple đúng thứ tự.
pub async fn join_three(a: i32, b: i32, c: i32) -> (i32, i32, i32) {
    todo!("dùng tokio::join! với ba async block")
}

/// Bài 5.3: `select!` với `biased` luôn chọn nhánh đầu tiên khi cả hai sẵn sàng.
pub async fn select_first(first: i32, second: i32) -> i32 {
    todo!(
        "dùng tokio::select! {{ biased; value = ready(first) => value, value = ready(second) => value }}"
    )
}

/// Bài 5.4: chạy đua hai `sleep`, trả `\"fast\"` hoặc `\"slow\"` theo future xong trước.
pub async fn race_label(fast_ms: u64, slow_ms: u64) -> &'static str {
    todo!(
        "dùng tokio::select! giữa sleep(Duration::from_millis(fast_ms)) và sleep(Duration::from_millis(slow_ms))"
    )
}

/// Bài 5.5: chạy future trong hàm đồng bộ bằng `Runtime::block_on`.
pub fn block_on_sum(values: Vec<i32>) -> i32 {
    todo!("tạo Runtime::new().unwrap() rồi block_on(async move {{ values.into_iter().sum() }})")
}

/// Bài 5.6: dùng `Handle` của runtime để block_on một future.
pub fn block_on_via_handle(value: i32) -> i32 {
    todo!(
        "tạo runtime, lấy runtime.handle().clone(), gọi handle.block_on(async move {{ value * 2 }})"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn joins_two_and_three_futures() {
        assert_eq!(join_pair(2, 5).await, 7);
        assert_eq!(join_pair(-4, 1).await, -3);
        assert_eq!(join_three(1, 2, 3).await, (1, 2, 3));
    }

    #[tokio::test]
    async fn select_uses_first_ready_branch() {
        assert_eq!(select_first(10, 20).await, 10);
        assert_eq!(select_first(-1, 1).await, -1);
    }

    #[tokio::test]
    async fn select_stops_at_faster_future() {
        assert_eq!(race_label(1, 60).await, "fast");
        assert_eq!(race_label(60, 1).await, "slow");
    }

    #[test]
    fn blocks_on_futures_from_sync_code() {
        assert_eq!(block_on_sum(vec![1, 2, 3, 4]), 10);
        assert_eq!(block_on_sum(Vec::new()), 0);
        assert_eq!(block_on_via_handle(21), 42);
    }

    #[test]
    fn ready_is_a_cheap_future() {
        let value = Runtime::new().unwrap().block_on(ready(7));
        assert_eq!(value, 7);
        let _ = Duration::from_millis(1);
    }
}
