//! Lesson 3 — `if let`, `let else`, binding `@`, `match` trên Option/Result và pattern lồng.
//!
//! `if let` hợp khi chỉ quan tâm một pattern. `let else` buộc nhánh không khớp
//! phải thoát khỏi phạm vi. Binding `@` gán giá trị khớp vào biến đồng thời vẫn
//! so khớp range. Pattern có thể LỒNG nhau, ví dụ `Some(Ok(n))`.

/// Bài 3.1: mô tả một `Option` bằng `if let`.
///
/// `Some(n)` → `"got {n}"`; `None` → `"nothing"`. Lưu ý `Some(0)` vẫn là "got 0".
pub fn describe(opt: Option<i32>) -> String {
    todo!(
        "if let Some(n) = opt {{ format!(\"got {{n}}\") }} else {{ \"nothing\".to_string() }}"
    )
}

/// Bài 3.2: dùng `let else` — chỉ nhận giá trị dương.
///
/// `None` hoặc giá trị <= 0 đều trả `Err`. Nhớ escape `{{` `}}` nếu dùng format!.
pub fn require_positive(opt: Option<i32>) -> Result<i32, String> {
    todo!(
        "let Some(n) = opt else {{ return Err(\"missing\".to_string()) }}; \
         if n > 0 {{ Ok(n) }} else {{ Err(format!(\"non-positive {{n}}\")) }}"
    )
}

/// Bài 3.3: gán điểm vào một dải bằng binding `@`.
///
/// Trả `"high {score}"` cho 90..=100, `"mid {score}"` cho 50..=89, `"low {score}"`
/// cho 0..=49, và `"invalid {score}"` cho > 100.
pub fn band(score: u32) -> String {
    todo!(
        "match score: n @ 90..=100 => format!(\"high {{n}}\"), \
         n @ 50..=89 => format!(\"mid {{n}}\"), n @ 0..=49 => format!(\"low {{n}}\"), \
         n => format!(\"invalid {{n}}\")"
    )
}

/// Bài 3.4: "làm phẳng" `Option<Result>` bằng match pattern LỒNG.
///
/// `Some(Ok(n))` → n; `Some(Err(msg))` → −1; `None` → 0.
pub fn flatten(value: Option<Result<i32, &'static str>>) -> i32 {
    todo!("match value: Some(Ok(n)) => n, Some(Err(_)) => -1, None => 0")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_some_including_zero() {
        assert_eq!(describe(Some(5)), "got 5");
        assert_eq!(describe(Some(0)), "got 0");
        assert_eq!(describe(Some(-3)), "got -3");
        assert_eq!(describe(None), "nothing");
    }

    #[test]
    fn require_positive_rejects_missing_and_non_positive() {
        assert_eq!(require_positive(Some(7)), Ok(7));
        assert_eq!(require_positive(Some(0)), Err("non-positive 0".to_string()));
        assert_eq!(require_positive(Some(-4)), Err("non-positive -4".to_string()));
        assert_eq!(require_positive(None), Err("missing".to_string()));
    }

    #[test]
    fn band_uses_binding_across_ranges() {
        assert_eq!(band(100), "high 100");
        assert_eq!(band(90), "high 90");
        assert_eq!(band(50), "mid 50");
        assert_eq!(band(89), "mid 89");
        assert_eq!(band(0), "low 0");
        assert_eq!(band(49), "low 49");
        assert_eq!(band(101), "invalid 101");
    }

    #[test]
    fn flattens_nested_option_result() {
        assert_eq!(flatten(Some(Ok(42))), 42);
        assert_eq!(flatten(Some(Ok(0))), 0);
        assert_eq!(flatten(Some(Err("boom"))), -1);
        assert_eq!(flatten(None), 0);
    }
}