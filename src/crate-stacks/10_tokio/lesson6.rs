//! Lesson 6 — `broadcast`, `watch`, `Notify` và `Barrier`.
//!
//! Đây là các primitive đồng bộ của tokio: `broadcast` gửi một giá trị cho
//! nhiều receiver, `watch` giữ giá trị mới nhất, `Notify` đánh thức task đang
//! chờ, còn `Barrier` buộc nhiều task gặp nhau tại cùng một điểm.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Barrier, Notify, broadcast, watch};

/// Bài 6.1: gửi `value` tới `receivers` receiver qua `broadcast`.
///
/// Trả các giá trị mỗi receiver nhận được, theo đúng thứ tự tạo receiver.
pub async fn broadcast_value(value: i32, receivers: usize) -> Vec<i32> {
    todo!(
        "tạo broadcast::channel(8); với mỗi receiver: tx.subscribe(), spawn recv().await; sau đó tx.send(value) (bỏ qua lỗi khi không có receiver); await tất cả theo thứ tự"
    )
}

/// Bài 6.2: dùng `watch` ghi `initial` rồi lần lượt ghi các `updates`; trả giá trị mới nhất.
pub async fn watch_latest(initial: i32, updates: &[i32]) -> i32 {
    todo!("tạo watch::channel(initial), tx.send từng update, rồi *rx.borrow()")
}

/// Bài 6.3: một task chờ `Notify`, task khác đánh thức rồi trả `value`.
pub async fn notify_once(value: i32) -> i32 {
    todo!(
        "tạo Arc<Notify>, spawn task notified().await rồi trả value, gọi notify_one(), await task"
    )
}

/// Bài 6.4: cho `parties` task cùng qua `Barrier` `rounds` lần; trả tổng số lượt chờ.
pub async fn barrier_rounds(parties: usize, rounds: usize) -> usize {
    todo!(
        "tạo Arc<Barrier::new(parties)>; spawn parties task, mỗi task gọi barrier.wait().await rounds lần rồi trả rounds; cộng kết quả"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn broadcasts_to_every_receiver() {
        assert_eq!(broadcast_value(7, 3).await, vec![7, 7, 7]);
        assert!(broadcast_value(9, 0).await.is_empty());
    }

    #[tokio::test]
    async fn watch_keeps_latest_value() {
        assert_eq!(watch_latest(0, &[1, 2, 3]).await, 3);
        assert_eq!(watch_latest(5, &[]).await, 5);
        assert_eq!(watch_latest(1, &[-1]).await, -1);
    }

    #[tokio::test]
    async fn notify_wakes_waiter() {
        assert_eq!(notify_once(42).await, 42);
        assert_eq!(notify_once(-1).await, -1);
    }

    #[tokio::test]
    async fn barrier_releases_all_parties() {
        assert_eq!(barrier_rounds(1, 3).await, 3);
        assert_eq!(barrier_rounds(3, 2).await, 6);
        assert_eq!(barrier_rounds(4, 0).await, 0);
    }

    #[test]
    fn primitives_are_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Notify>();
        assert_send_sync::<Barrier>();
        let _ = Duration::from_millis(1);
    }
}
