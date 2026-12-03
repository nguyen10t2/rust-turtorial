//! Lesson 1 — chuyển đổi không thất bại với `From` và `Into`.

#[derive(Debug, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    /// Bài 1.0: trả phần chuỗi bên trong.
    pub fn as_str(&self) -> &str {
        todo!("dùng &self.0")
    }
}

impl From<&str> for Name {
    fn from(value: &str) -> Self {
        todo!("trả Name(value.to_string())")
    }
}

impl From<String> for Name {
    fn from(value: String) -> Self {
        todo!("trả Name(value)")
    }
}

impl From<Name> for String {
    fn from(value: Name) -> Self {
        todo!("trả value.0 — di chuyển String ra khỏi Name")
    }
}

/// Bài 1.1: nhận bất cứ thứ gì chuyển được thành `Name`.
pub fn to_name<T: Into<Name>>(value: T) -> Name {
    todo!("dùng value.into()")
}

/// Bài 1.2: chuyển toàn bộ phần tử của Vec thành `String`.
pub fn into_strings<T>(values: Vec<T>) -> Vec<String>
where
    T: Into<String>,
{
    todo!("dùng values.into_iter().map(Into::into).collect()")
}

/// Bài 1.3: nhận `Into<String>` rồi trả độ dài chuỗi.
pub fn text_len<T: Into<String>>(value: T) -> usize {
    todo!("dùng value.into().len()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_name_and_string() {
        assert_eq!(Name::from("an").as_str(), "an");
        assert_eq!(Name::from(String::from("binh")), Name("binh".to_string()));
        assert_eq!(String::from(Name::from("chi")), "chi");
    }

    #[test]
    fn accepts_any_into_name() {
        assert_eq!(to_name("an").as_str(), "an");
        assert_eq!(to_name(String::from("binh")).as_str(), "binh");
        assert_eq!(to_name(Name::from("chi")).as_str(), "chi");
    }

    #[test]
    fn converts_collections_and_measures_text() {
        assert_eq!(
            into_strings(vec!["a", "b"]),
            vec!["a".to_string(), "b".to_string()]
        );
        assert_eq!(into_strings(Vec::<&str>::new()), Vec::<String>::new());
        assert_eq!(text_len("rust"), 4);
        assert_eq!(text_len(String::from("chào")), 5); // "chào" có 4 ký tự nhưng 5 byte
    }
}
