//! Lesson 2 — `Clone`.
//!
//! `Clone` cần gọi tường minh bằng `.clone()`. Derive Clone sẽ clone từng trường,
//! gồm cả vùng dữ liệu được sở hữu bởi `String` và `Vec`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub tags: Vec<String>,
}

/// Bài 2.1: clone profile, thêm tag vào bản clone và giữ nguyên bản gốc.
pub fn clone_with_tag(profile: &Profile, tag: &str) -> Profile {
    todo!("clone bản gốc bằng .clone(), push tag mới vào bản clone rồi trả về")
}

/// Bài 2.2: nhân đôi danh sách profile bằng cách clone từng phần tử.
pub fn double_profiles(profiles: &[Profile]) -> Vec<Profile> {
    todo!("dùng .iter().flat_map(|p| [p.clone(), p.clone()]).collect() để mỗi profile xuất hiện 2 lần")
}

/// Bài 2.3: tạo bộ lời chào độc lập cho từng tên.
pub fn greetings(names: &[String]) -> Vec<String> {
    todo!("clone từng String khỏi slice rồi format thành \"Xin chào, {{}}!\" — gốc trong slice vẫn còn")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Profile {
        Profile {
            name: String::from("An"),
            tags: vec![String::from("rust")],
        }
    }

    #[test]
    fn clone_is_independent() {
        let profile = sample();
        let cloned = clone_with_tag(&profile, "beginner");
        assert_eq!(cloned.tags, vec!["rust", "beginner"]);
        assert_eq!(profile.tags, vec!["rust"]);
    }

    #[test]
    fn doubles_each_profile() {
        let profiles = vec![sample()];
        let doubled = double_profiles(&profiles);
        assert_eq!(doubled.len(), 2);
        assert_eq!(doubled, vec![sample(), sample()]);
        assert_eq!(profiles.len(), 1);
    }

    #[test]
    fn builds_independent_greetings() {
        let names = vec![String::from("An"), String::from("Bình")];
        let built = greetings(&names);
        assert_eq!(built[0], "Xin chào, An!");
        assert_eq!(built[1], "Xin chào, Bình!");
        assert_eq!(names, vec!["An", "Bình"]);
        assert_eq!(greetings(&[]), Vec::<String>::new());
    }
}
