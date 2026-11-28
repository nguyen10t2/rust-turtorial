//! Lesson 1 — `match`, range pattern, match guard và binding.
//!
//! `match` phải bao phủ mọi trường hợp. Range pattern (`90..=100`) gom nhiều giá
//! trị; match guard (`x if x > 0`) thêm điều kiện; một pattern có thể gán giá trị
//! khớp vào một biến (binding) để dùng ở thân nhánh.

/// Bài 1.1: xếp mã trạng thái HTTP vào nhóm.
///
/// 1xx info, 2xx success, 3xx redirect, 4xx client error, 5xx server error,
/// ngoài các dải trên trả "unknown".
pub fn http_class(code: u16) -> &'static str {
    todo!(
        "match code với range: 100..=199 \"info\", 200..=299 \"success\", \
         300..=399 \"redirect\", 400..=499 \"client error\", 500..=599 \"server error\", \
         _ \"unknown\""
    )
}

/// Bài 1.2: số ngày của một tháng (năm không nhuận).
///
/// Trả `Some(days)` cho tháng 1–12 (tháng 2 là 28), `None` cho tháng ngoài 1–12.
pub fn days_in_month(month: u8) -> Option<u8> {
    todo!(
        "match month: 1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31); \
         4 | 6 | 9 | 11 => Some(30); 2 => Some(28); _ => None"
    )
}

/// Bài 1.3: đọc một chữ số từ ký tự.
///
/// `'0'`..=`'9'` trả `Some(giá_trị)`; ký tự khác trả `None`.
pub fn parse_digit(ch: char) -> Option<u8> {
    todo!("match ch: c @ '0'..='9' => Some(c as u8 - b'0'), _ => None")
}

/// Bài 1.4: phân loại số nguyên, có dùng binding và match guard.
///
/// "empty" nếu 0; "negative" nếu < 0; "single" nếu 1..=9; còn lại "large".
pub fn classify(n: i32) -> &'static str {
    todo!(
        "match n: 0 => \"empty\", x if x < 0 => \"negative\", \
         1..=9 => \"single\", _ => \"large\""
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_http_ranges_and_unknown() {
        assert_eq!(http_class(100), "info");
        assert_eq!(http_class(199), "info");
        assert_eq!(http_class(204), "success");
        assert_eq!(http_class(301), "redirect");
        assert_eq!(http_class(404), "client error");
        assert_eq!(http_class(500), "server error");
        assert_eq!(http_class(599), "server error");
        assert_eq!(http_class(0), "unknown");
        assert_eq!(http_class(600), "unknown");
        assert_eq!(http_class(u16::MAX), "unknown");
    }

    #[test]
    fn returns_days_per_month_with_invalid_input() {
        assert_eq!(days_in_month(1), Some(31));
        assert_eq!(days_in_month(2), Some(28));
        assert_eq!(days_in_month(4), Some(30));
        assert_eq!(days_in_month(12), Some(31));
        assert_eq!(days_in_month(0), None);
        assert_eq!(days_in_month(13), None);
    }

    #[test]
    fn parses_single_digit_chars() {
        assert_eq!(parse_digit('0'), Some(0));
        assert_eq!(parse_digit('7'), Some(7));
        assert_eq!(parse_digit('9'), Some(9));
        assert_eq!(parse_digit('a'), None);
        assert_eq!(parse_digit(' '), None);
        assert_eq!(parse_digit('/'), None);
    }

    #[test]
    fn classifies_integers_with_guard_and_binding() {
        assert_eq!(classify(0), "empty");
        assert_eq!(classify(-1), "negative");
        assert_eq!(classify(i32::MIN), "negative");
        assert_eq!(classify(1), "single");
        assert_eq!(classify(9), "single");
        assert_eq!(classify(10), "large");
    }
}