use crate::work::ideas::idea_word::IdeaWord;
use crate::work::talk::speaker::Speaker;

/// What a word looks like in the post. The coordinator's bot says all of them, so it names the
/// colleague whose idea it is.
pub fn name_word(word: &IdeaWord) -> String {
    if word.speaker == Speaker::Coordinator {
        return word.text.clone();
    }

    format!("From the {}: {}", word.speaker.name(), word.text)
}
