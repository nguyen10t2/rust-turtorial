//! Lesson 4 — `anyhow`: `ensure!`, context cho `Option`, downcast và chain.

use anyhow::{Context, Result, ensure};

#[derive(Debug, thiserror::Error)]
#[error("quota exceeded: {used}/{limit}")]
pub struct QuotaError {
    pub used: u32,
    pub limit: u32,
}

/// Bài 4.1: kiểm tra quota, vượt mức thì trả `QuotaError`.
pub fn check_quota(used: u32, limit: u32) -> Result<()> {
    todo!("dùng ensure!(used <= limit, QuotaError {{ used, limit }})")
}

/// Bài 4.2: parse `Option<&str>`; `None` phải có context `"missing input"`.
pub fn parse_optional(input: Option<&str>) -> Result<i32> {
    todo!("dùng input.context(\"missing input\")?, parse::<i32>().context(\"not a number\")")
}

/// Bài 4.3: phân loại lỗi dựa trên kiểu gốc bằng `downcast_ref`.
///
/// QuotaError → `"quota"`, lỗi khác → `"other"`.
pub fn classify(error: &anyhow::Error) -> &'static str {
    todo!("dùng error.downcast_ref::<QuotaError>() để trả \"quota\" hoặc \"other\"")
}

/// Bài 4.4: đếm số lớp lỗi trong chain của `anyhow::Error`.
pub fn chain_len(error: &anyhow::Error) -> usize {
    todo!("dùng error.chain().count()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_quota() {
        assert!(check_quota(3, 3).is_ok());
        assert!(check_quota(2, 3).is_ok());

        let error = check_quota(4, 3).unwrap_err();
        assert_eq!(error.to_string(), "quota exceeded: 4/3");
        assert_eq!(classify(&error), "quota");
    }

    #[test]
    fn adds_context_to_missing_and_invalid_input() {
        let missing = parse_optional(None).unwrap_err();
        assert!(format!("{missing:#}").contains("missing input"));
        assert_eq!(classify(&missing), "other");

        let invalid = parse_optional(Some("abc")).unwrap_err();
        assert!(format!("{invalid:#}").contains("not a number"));
        assert_eq!(parse_optional(Some("42")).unwrap(), 42);
    }

    #[test]
    fn exposes_chain_length() {
        let error = parse_optional(Some("abc")).unwrap_err();
        assert!(chain_len(&error) >= 2);
        assert_eq!(chain_len(&check_quota(4, 3).unwrap_err()), 1);
    }
}
