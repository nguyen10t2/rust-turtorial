//! Lesson 1 — `tokio::spawn` và `JoinHandle`.
//!
//! `tokio::spawn` đưa một future lên runtime để chạy độc lập. Future phải
//! `Send + 'static`, và giá trị trả về được lấy qua `.await` trên `JoinHandle`.

/// Bài 1.1: spawn một task trả lại `value`.
pub async fn spawn_value(value: i32) -> i32 {
    todo!("dùng tokio::spawn(async move {{ value }}) rồi await handle và unwrap kết quả")
}

/// Bài 1.2: spawn hai task tính riêng rồi cộng kết quả.
pub async fn spawn_sum(left: i32, right: i32) -> i32 {
    todo!("spawn hai task (hoặc một task) rồi await các handle và cộng")
}

/// Bài 1.3: spawn mỗi phần tử thành một task, trả kết quả theo đúng thứ tự đầu vào.
pub async fn spawn_many(values: Vec<i32>) -> Vec<i32> {
    todo!(
        "map từng value thành tokio::spawn, thu các JoinHandle vào Vec, rồi await lần lượt theo thứ tự"
    )
}

/// Bài 1.4: spawn một task tính tổng, trả `JoinHandle` để người gọi tự await.
pub fn spawn_total(values: Vec<i32>) -> tokio::task::JoinHandle<i32> {
    todo!("dùng tokio::spawn(async move {{ values.into_iter().sum() }})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn returns_value_from_spawned_task() {
        assert_eq!(spawn_value(7).await, 7);
        assert_eq!(spawn_value(-3).await, -3);
    }

    #[tokio::test]
    async fn sums_results_from_tasks() {
        assert_eq!(spawn_sum(2, 5).await, 7);
        assert_eq!(spawn_sum(-4, 1).await, -3);
    }

    #[tokio::test]
    async fn preserves_input_order_across_tasks() {
        assert_eq!(spawn_many(vec![3, 1, 2]).await, vec![3, 1, 2]);
        assert_eq!(spawn_many(Vec::new()).await, Vec::<i32>::new());
    }

    #[tokio::test]
    async fn exposes_join_handle_to_caller() {
        let total = spawn_total(vec![1, 2, 3]).await.unwrap();
        assert_eq!(total, 6);
    }
}
