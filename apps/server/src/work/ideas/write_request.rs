use super::idea::Idea;

/// What the owner approved, as the task the office plans from.
pub fn write_request(idea: &Idea) -> String {
    let index = idea.approved_word.unwrap_or_else(|| idea.newest_version());
    let text = idea.words.get(index).map_or("", |word| word.text.as_str());
    let comments: Vec<String> = idea
        .comments_after(index)
        .iter()
        .map(|comment| format!("- {comment}"))
        .collect();
    let added = if comments.is_empty() {
        String::new()
    } else {
        format!("\n\nThe owner added:\n{}", comments.join("\n"))
    };

    format!("{}\n\n{text}{added}", idea.title)
}

#[cfg(test)]
mod tests {
    use super::write_request;
    use crate::work::ideas::idea::Idea;
    use crate::work::ideas::idea_word::IdeaWord;
    use crate::work::talk::speaker::Speaker;

    #[test]
    fn asks_for_the_approved_version_with_what_the_owner_added_to_it() {
        let mut idea = Idea::new(
            "shop",
            "Gift cards",
            IdeaWord::version(Speaker::Coordinator, "By mail."),
        );
        idea.words.push(IdeaWord::new(Speaker::Owner, "Better by link."));
        idea.words.push(IdeaWord::version(Speaker::Coordinator, "By link."));
        idea.words.push(IdeaWord::new(Speaker::Owner, "With a note."));

        assert_eq!(
            write_request(&idea),
            "Gift cards\n\nBy link.\n\nThe owner added:\n- With a note."
        );
        idea.approved_word = Some(0);
        assert_eq!(
            write_request(&idea),
            "Gift cards\n\nBy mail.\n\nThe owner added:\n- Better by link."
        );
    }
}
