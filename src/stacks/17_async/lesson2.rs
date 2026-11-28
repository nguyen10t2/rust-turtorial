//! Lesson 2 — phối hợp nhiều future với `join!` và `select!`.
//!
//! `tokio::join!` đợi tất cả future; `tokio::select!` đợi future đầu tiên hoàn
//! tất rồi hủy phần còn lại. Các test dùng future thuần túy nên kết quả ổn định,
//! không phụ thuộc thời gian hay mạng.

/// Bài 2.1: chạy đồng thời hai future đã sẵn có và trả kết quả theo thứ tự.
pub async fn join_values(left: i32, right: i32) -> (i32, i32) {
    todo!("Dùng tokio::join! với hai future trả về left và right")
}

/// Bài 2.2: gom kết quả của ba future bằng `join!` thành một tuple.
pub async fn join_three(a: i32, b: i32, c: i32) -> (i32, i32, i32) {
    todo!("Dùng tokio::join! với ba future lần lượt trả a, b, c rồi trả tuple")
}

/// Bài 2.3: trả giá trị của future hoàn tất trước giữa `left` và `right`.
///
/// Dùng `tokio::select!`; vì cả hai future sẵn sàng ngay, kết quả là một trong
/// hai giá trị đầu vào (không xác định bên nào).
pub async fn first_ready(left: i32, right: i32) -> i32 {
    todo!(
        "Dùng tokio::select! trên hai async block, mỗi nhánh trả một giá trị \
         rồi .await kết quả"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn returns_both_results_in_input_order() {
        assert_eq!(join_values(3, 8).await, (3, 8));
        assert_eq!(join_values(6, 6).await, (6, 6));
    }

    #[tokio::test]
    async fn joins_three_futures_as_a_tuple() {
        assert_eq!(join_three(1, 2, 3).await, (1, 2, 3));
        assert_eq!(join_three(-1, 0, 1).await, (-1, 0, 1));
    }

    #[tokio::test]
    async fn returns_one_of_the_ready_values() {
        let result = first_ready(10, 20).await;
        assert!(result == 10 || result == 20);
    }
}
