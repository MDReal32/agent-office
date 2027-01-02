/// What became of the files that came with a message.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SavedPictures {
    /// The pictures, as the office's chat names them.
    pub image_ids: Vec<String>,
    /// The names of the files the office can't show anybody.
    pub unread: Vec<String>,
}

impl SavedPictures {
    /// The message's text, with a line about the files nobody here can see.
    pub fn complete(&self, text: &str) -> String {
        if self.unread.is_empty() {
            return text.to_owned();
        }

        format!(
            "{text}\n[I sent this too, but you can't open it: {}]",
            self.unread.join(", ")
        )
        .trim_start()
        .to_owned()
    }

    /// The message's text for those who are shown none of its files.
    pub fn mention(&self, text: &str) -> String {
        if self.image_ids.is_empty() && self.unread.is_empty() {
            return text.to_owned();
        }

        format!("{text}\n[I sent pictures or files with this, but you can't see them.]")
    }
}

#[cfg(test)]
mod tests {
    use super::SavedPictures;

    #[test]
    fn names_what_can_not_be_opened() {
        let mut saved = SavedPictures::default();
        assert_eq!(saved.complete("Look"), "Look");

        saved.unread = vec!["plan.pdf".to_owned(), "talk.ogg".to_owned()];

        assert_eq!(
            saved.complete("Look"),
            "Look\n[I sent this too, but you can't open it: plan.pdf, talk.ogg]"
        );
    }
}
