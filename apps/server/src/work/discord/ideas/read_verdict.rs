use serde_json::Value;

use super::constants::{APPROVE, REJECT};
use crate::work::ideas::idea_state::IdeaState;

/// What an emoji decides about an idea, in any skin colour.
pub fn read_verdict(emoji: &Value) -> Option<IdeaState> {
    let name = emoji["name"].as_str().filter(|_| emoji["id"].is_null())?;
    if name.starts_with(APPROVE) {
        return Some(IdeaState::Approved);
    }

    name.starts_with(REJECT).then_some(IdeaState::Rejected)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::read_verdict;
    use crate::work::ideas::idea_state::IdeaState;

    #[test]
    fn knows_the_thumbs_and_nothing_else() {
        let read = |name: &str| read_verdict(&json!({ "id": null, "name": name }));

        assert_eq!(read("👍"), Some(IdeaState::Approved));
        assert_eq!(read("👍🏽"), Some(IdeaState::Approved));
        assert_eq!(read("👎🏿"), Some(IdeaState::Rejected));
        assert_eq!(read("🎉"), None);
        assert_eq!(read_verdict(&json!({ "id": "5", "name": "👍" })), None);
    }
}
