//! Lesson 3 — `Debug` và `PartialEq`/`Eq`.
//!
//! `Debug` dùng để inspect giá trị; `PartialEq` cung cấp so sánh `==`/`!=`.

#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

/// Bài 3.1: kiểm tra hai task bằng nhau ở cả title và trạng thái.
pub fn same_task(left: &Task, right: &Task) -> bool {
    todo!("so sánh trực tiếp left == right nhờ derive PartialEq")
}

/// Bài 3.2: chuyển trạng thái done của task thành giá trị ngược lại.
pub fn toggle(task: &Task) -> Task {
    todo!("trả Task {{ title: task.title.clone(), done: !task.done }}")
}

/// Bài 3.3: lọc ra những task chưa hoàn thành.
pub fn pending(tasks: &[Task]) -> Vec<Task> {
    todo!("tasks.iter().filter(|t| !t.done).cloned().collect() — cần derive Clone hoặc dựng Task mới")
}

/// Bài 3.4: mô tả số lượng đã hoàn thành / tổng số bằng Debug của tuple.
pub fn summary(tasks: &[Task]) -> String {
    todo!("đếm số task có done == true rồi format!(\"{{:?}}\", (done, tasks.len()))")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(title: &str, done: bool) -> Task {
        Task {
            title: String::from(title),
            done,
        }
    }

    #[test]
    fn compares_all_fields() {
        let a = task("Learn Rust", false);
        let same = task("Learn Rust", false);
        let different = task("Learn Rust", true);
        let renamed = task("Learn Rustbook", false);
        assert!(same_task(&a, &same));
        assert!(!same_task(&a, &different));
        assert!(!same_task(&a, &renamed));
    }

    #[test]
    fn toggles_done_flag() {
        assert_eq!(
            toggle(&task("Read", false)),
            task("Read", true)
        );
        assert_eq!(toggle(&task("Read", true)), task("Read", false));
    }

    #[test]
    fn filters_pending_tasks() {
        let tasks = vec![
            task("a", false),
            task("b", true),
            task("c", false),
        ];
        assert_eq!(pending(&tasks), vec![task("a", false), task("c", false)]);
        assert!(pending(&[task("x", true)]).is_empty());
        assert!(pending(&[]).is_empty());
    }

    #[test]
    fn formats_summary_via_debug() {
        let tasks = vec![task("a", true), task("b", true), task("c", false)];
        assert_eq!(summary(&tasks), "(2, 3)");
        assert_eq!(summary(&[]), "(0, 0)");
        assert!(format!("{:?}", task("Learn Rust", false)).contains("Learn Rust"));
    }
}
