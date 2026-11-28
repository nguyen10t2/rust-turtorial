//! Lesson 3 — Nối, format và tách chuỗi.
//! Thực hành `push`, `push_str`, `format!`, `split`, `char_indices`.

/// Bài 3.1: nối các từ bằng một dấu cách, không thêm space đầu/cuối.
pub fn join_words(words: &[&str]) -> String {
    todo!("nối các phần tử của words bằng words.join với dấu cách")
}

/// Bài 3.2: trả về câu theo mẫu `name: score`.
pub fn format_score(name: &str, score: u32) -> String {
    todo!("dùng format! để ghép name, dấu hai chấm và score")
}

/// Bài 3.3: viết hoa chữ cái đầu, phần còn lại giữ nguyên.
/// Chuỗi rỗng trả rỗng.
pub fn capitalize_first(word: &str) -> String {
    todo!("dùng char_indices tách ký tự đầu, chữ đầu to_uppercase rồi nối phần còn lại")
}

/// Bài 3.4: tách một dòng CSV đơn giản thành các trường theo dấu phẩy.
/// Không bỏ khoảng trắng; trả Vec các slice mượn từ input.
pub fn split_csv(line: &str) -> Vec<&str> {
    todo!("dùng line.split(',') rồi collect thành Vec<&str>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_words_with_single_spaces() {
        assert_eq!(join_words(&["learn", "Rust", "today"]), "learn Rust today");
        assert_eq!(join_words(&[]), "");
        assert_eq!(join_words(&["only"]), "only");
    }

    #[test]
    fn formats_owned_output() {
        assert_eq!(format_score("An", 42), "An: 42");
    }

    #[test]
    fn capitalizes_first_letter() {
        assert_eq!(capitalize_first("rust"), "Rust");
        assert_eq!(capitalize_first("Rust"), "Rust");
        assert_eq!(capitalize_first("chào"), "Chào");
        assert_eq!(capitalize_first(""), "");
        assert_eq!(capitalize_first("1abc"), "1abc");
    }

    #[test]
    fn splits_csv_line() {
        assert_eq!(split_csv("a,b,c"), vec!["a", "b", "c"]);
        assert_eq!(split_csv("only"), vec!["only"]);
        assert_eq!(split_csv("a,,b"), vec!["a", "", "b"]);
    }
}