//! Lesson 4 — `try_join!`, `spawn_blocking`, `yield_now` và `JoinSet`.

use std::num::ParseIntError;

use tokio::task::JoinSet;

/// Bài 4.1: parse hai chuỗi song song bằng `tokio::try_join!` rồi cộng.
pub async fn try_add(left: &str, right: &str) -> Result<i32, ParseIntError> {
    todo!(
        "dùng tokio::try_join!(async move {{ left.parse::<i32>() }}, async move {{ right.parse::<i32>() }})?"
    )
}

/// Bài 4.2: tính tổng `1..=n` trên blocking thread pool.
pub async fn compute_blocking(n: u64) -> u64 {
    todo!("dùng tokio::task::spawn_blocking(move || (1..=n).sum::<u64>()).await.unwrap()")
}

/// Bài 4.3: nhường quyền chạy `times` lần, trả số lần đã nhường.
pub async fn count_yields(times: usize) -> usize {
    todo!("lặp times lần, gọi tokio::task::yield_now().await, trả times")
}

/// Bài 4.4: spawn các giá trị bằng `JoinSet` và cộng kết quả.
pub async fn join_set_sum(values: Vec<i32>) -> i32 {
    todo!(
        "tạo JoinSet, spawn từng value, while let Some(result) = set.join_next().await cộng result.unwrap()"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn joins_fallible_parses() {
        assert_eq!(try_add("2", "5").await.unwrap(), 7);
        assert_eq!(try_add("-4", "1").await.unwrap(), -3);
        assert!(try_add("7", "x").await.is_err());
        assert!(try_add("x", "7").await.is_err());
    }

    #[tokio::test]
    async fn runs_blocking_work() {
        assert_eq!(compute_blocking(0).await, 0);
        assert_eq!(compute_blocking(1).await, 1);
        assert_eq!(compute_blocking(100).await, 5050);
    }

    #[tokio::test]
    async fn yields_requested_number_of_times() {
        assert_eq!(count_yields(0).await, 0);
        assert_eq!(count_yields(3).await, 3);
    }

    #[tokio::test]
    async fn collects_join_set_results() {
        assert_eq!(join_set_sum(vec![1, 2, 3]).await, 6);
        assert_eq!(join_set_sum(Vec::new()).await, 0);
    }
}
