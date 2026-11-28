//! Lesson 1 — future và `async`/`await`, tuần tự so với đồng thời.
//!
//! Gọi một `async fn` tạo ra một future; công việc chỉ tiến triển khi future
//! được poll. `.await` tạm dừng tác vụ hiện tại cho đến khi future hoàn tất,
//! mà không chặn thread thực thi. `tokio::join!` chạy nhiều future đồng thời.

use tokio::join;

async fn value_of(value: i32) -> i32 {
    value
}

/// Bài 1.1: await tuần tự hai future rồi trả tổng của chúng.
pub async fn sum_sequential(left: i32, right: i32) -> i32 {
    todo!("Gọi value_of(left).await cộng với value_of(right).await")
}

/// Bài 1.2: chạy hai future đồng thời bằng `tokio::join!` rồi trả tổng.
///
/// Kết quả giống `sum_sequential`, nhưng hai future được poll cùng lúc.
pub async fn sum_concurrent(left: i32, right: i32) -> i32 {
    todo!("Dùng join!(value_of(left), value_of(right)).await để lấy (a, b) rồi cộng")
}

/// Bài 1.3: dùng một async block để tính tổng ba giá trị trong nội bộ.
///
/// Async block tạo một future ẩn danh; `.await` nó ngay tại chỗ.
pub async fn sum_block(values: [i32; 3]) -> i32 {
    todo!("Gọi một async block tính tổng values rồi .await nó")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn awaits_both_values_and_sums_them() {
        assert_eq!(sum_sequential(2, 5).await, 7);
        assert_eq!(sum_sequential(-4, 1).await, -3);
    }

    #[tokio::test]
    async fn concurrent_sum_matches_sequential_sum() {
        assert_eq!(sum_concurrent(2, 5).await, 7);
        assert_eq!(sum_concurrent(-4, 1).await, -3);
        assert_eq!(sum_concurrent(0, 0).await, 0);
    }

    #[tokio::test]
    async fn awaits_an_async_block() {
        assert_eq!(sum_block([1, 2, 3]).await, 6);
        assert_eq!(sum_block([0, 0, 0]).await, 0);
    }
}
