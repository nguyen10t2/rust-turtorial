//! Lesson 3 — chia sẻ state với `Arc`, `Mutex`, `RwLock` và `Semaphore`.

use std::sync::Arc;

use tokio::sync::{Mutex, RwLock, Semaphore};

/// Bài 3.1: spawn `tasks` task cùng tăng một biến đếm, trả giá trị cuối.
pub async fn increment_shared(tasks: usize) -> i32 {
    todo!(
        "tạo Arc<Mutex<i32>>, spawn tasks lần, mỗi task lock và += 1, await hết rồi trả *lock.await"
    )
}

/// Bài 3.2: ghi `value` vào `Arc<RwLock<_>>` rồi đọc lại.
pub async fn write_then_read(value: i32) -> i32 {
    todo!("tạo Arc<RwLock<i32>>, write().await gán value, rồi read().await copy ra")
}

/// Bài 3.3: chạy `tasks` task nhưng tối đa `limit` task đồng thời.
///
/// Trả số task đã hoàn thành.
pub async fn limited_concurrency(tasks: usize, limit: usize) -> usize {
    todo!(
        "tạo Arc<Semaphore::new(limit)>; mỗi task acquire_owned().await, trả 1; await tất cả và cộng"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn increments_shared_counter() {
        assert_eq!(increment_shared(0).await, 0);
        assert_eq!(increment_shared(5).await, 5);
        assert_eq!(increment_shared(100).await, 100);
    }

    #[tokio::test]
    async fn writes_and_reads_rwlock() {
        assert_eq!(write_then_read(42).await, 42);
        assert_eq!(write_then_read(-1).await, -1);
    }

    #[tokio::test]
    async fn limits_concurrent_tasks() {
        assert_eq!(limited_concurrency(10, 2).await, 10);
        assert_eq!(limited_concurrency(0, 3).await, 0);
    }
}
