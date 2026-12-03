//! Lesson 2 — channel, oneshot và timeout.
//!
//! Tokio cung cấp channel bất đồng bộ: `mpsc` cho nhiều producer/một consumer,
//! `oneshot` cho đúng một giá trị. `tokio::time::timeout` giới hạn thời gian chờ
//! mà không chặn thread.

use std::future::Future;
use std::time::Duration;

/// Bài 2.1: cộng các giá trị được gửi qua `mpsc` channel.
pub async fn channel_sum(values: Vec<i32>) -> i32 {
    todo!(
        "tạo mpsc::channel, spawn producer gửi từng value, consumer recv trong while let và cộng dồn"
    )
}

/// Bài 2.2: gửi một giá trị qua `oneshot` từ task khác rồi trả lại.
pub async fn oneshot_roundtrip(value: i32) -> i32 {
    todo!("tạo oneshot::channel, spawn task send(value), await receiver và unwrap")
}

/// Bài 2.3: chạy future với giới hạn thời gian; quá hạn trả `None`.
pub async fn with_timeout<F, T>(duration: Duration, future: F) -> Option<T>
where
    F: Future<Output = T>,
{
    todo!("dùng tokio::time::timeout(duration, future).await.ok()")
}

/// Bài 2.4: gửi nhiều giá trị qua `mpsc` và trả về đúng thứ tự nhận được.
pub async fn collect_channel(values: Vec<i32>) -> Vec<i32> {
    todo!("tạo mpsc::channel, spawn producer gửi từng value, consumer thu vào Vec theo thứ tự recv")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::sleep;

    #[tokio::test]
    async fn sums_values_from_channel() {
        assert_eq!(channel_sum(vec![1, 2, 3, 4]).await, 10);
        assert_eq!(channel_sum(Vec::new()).await, 0);
    }

    #[tokio::test]
    async fn sends_one_value_over_oneshot() {
        assert_eq!(oneshot_roundtrip(42).await, 42);
    }

    #[tokio::test]
    async fn times_out_slow_futures() {
        let fast = with_timeout(Duration::from_secs(1), async { 7 }).await;
        assert_eq!(fast, Some(7));

        let slow = with_timeout(Duration::from_millis(10), async {
            sleep(Duration::from_secs(1)).await;
            9
        })
        .await;
        assert_eq!(slow, None);
    }

    #[tokio::test]
    async fn preserves_channel_order() {
        assert_eq!(collect_channel(vec![5, 1, 3]).await, vec![5, 1, 3]);
        assert!(collect_channel(Vec::new()).await.is_empty());
    }
}
