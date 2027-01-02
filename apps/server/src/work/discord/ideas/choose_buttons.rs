use serde_json::{Value, json};

use super::constants::{APPROVE, BUTTON, BUTTON_GREEN, BUTTON_GREY, BUTTON_RED, BUTTON_ROW, REJECT};
use crate::work::ideas::idea::Idea;
use crate::work::ideas::idea_state::IdeaState;

/// The buttons under one version of an idea: two to decide with while it is open, and then a dead one
/// that shows the verdict.
pub fn choose_buttons(idea: &Idea, index: usize) -> Value {
    let button = |id: &str, style: u64, emoji: &str, label: &str, is_dead: bool| {
        json!({
            "type": BUTTON,
            "custom_id": id,
            "style": style,
            "emoji": { "name": emoji },
            "label": label,
            "disabled": is_dead
        })
    };
    let buttons = match idea.state {
        IdeaState::Open => vec![
            button(APPROVE, BUTTON_GREEN, "👍", "Build it", false),
            button(REJECT, BUTTON_RED, "👎", "No", false),
        ],
        IdeaState::Approved if idea.approved_word == Some(index) => {
            vec![button(APPROVE, BUTTON_GREY, "✅", "Approved", true)]
        }
        IdeaState::Rejected => vec![button(REJECT, BUTTON_GREY, "❌", "Rejected", true)],
        IdeaState::Approved | IdeaState::Dropped => return json!([]),
    };

    json!([{ "type": BUTTON_ROW, "components": buttons }])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::choose_buttons;
    use crate::work::ideas::idea::Idea;
    use crate::work::ideas::idea_state::IdeaState;
    use crate::work::ideas::idea_word::IdeaWord;
    use crate::work::talk::speaker::Speaker;

    #[test]
    fn leaves_nothing_to_press_once_it_is_decided() {
        let mut idea = Idea::new(
            "shop",
            "Gift cards",
            IdeaWord::version(Speaker::Coordinator, "By mail."),
        );
        idea.words.push(IdeaWord::version(Speaker::Coordinator, "By link."));
        let labels = |idea: &Idea, index: usize| -> Vec<(String, bool)> {
            let row = &choose_buttons(idea, index)[0]["components"];
            let buttons = row.as_array().into_iter().flatten();

            buttons
                .map(|button| {
                    let label = button["label"].as_str().unwrap().to_owned();
                    (label, button["disabled"].as_bool().unwrap())
                })
                .collect()
        };

        assert_eq!(
            labels(&idea, 0),
            [("Build it".to_owned(), false), ("No".to_owned(), false)]
        );
        idea.state = IdeaState::Approved;
        idea.approved_word = Some(1);
        assert_eq!(choose_buttons(&idea, 0), json!([]));
        assert_eq!(labels(&idea, 1), [("Approved".to_owned(), true)]);
        idea.state = IdeaState::Rejected;
        assert_eq!(labels(&idea, 0), [("Rejected".to_owned(), true)]);
    }
}
