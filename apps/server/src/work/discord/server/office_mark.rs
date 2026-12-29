use serde::{Deserialize, Serialize};

use super::constants::MARK_NAME_LIMIT;

/// What an office leaves in a server it uses: its name for the owner, and its id, since two offices can
/// share a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfficeMark {
    pub name: String,
    pub id: String,
}

impl OfficeMark {
    /// The mark of an office of this name, on one line and short enough that a topic always has room
    /// for it.
    pub fn new(name: &str, id: String) -> Self {
        let words: Vec<&str> = name.split_whitespace().collect();

        Self {
            name: words.join(" ").chars().take(MARK_NAME_LIMIT).collect(),
            id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OfficeMark;

    #[test]
    fn keeps_the_name_on_one_short_line() {
        assert_eq!(
            OfficeMark::new(" Example\n  Office ", "id".to_owned()).name,
            "Example Office"
        );
        assert_eq!(OfficeMark::new(&"a".repeat(300), "id".to_owned()).name.len(), 100);
    }
}
