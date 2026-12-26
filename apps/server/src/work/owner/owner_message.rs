use super::owner_note::OwnerNote;

/// One message to the owner, made of everything that may go out now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerMessage {
    pub notes: Vec<OwnerNote>,
    pub text: String,
    /// What was too long for it.
    pub rest: Option<String>,
}

impl OwnerMessage {
    /// Whether it only repeats what the owner is reading in the office, so it makes no sound.
    pub fn is_silent(&self) -> bool {
        self.notes.iter().all(|note| note.quote.is_some())
    }

    /// The pictures of the office's chat to show with it.
    pub fn image_ids(&self) -> Vec<String> {
        self.notes.iter().flat_map(|note| note.image_ids.clone()).collect()
    }

    /// Names the message by its notes, so sending it twice can be told from sending two.
    pub fn nonce(&self) -> String {
        let ids = || self.notes.iter().map(|note| note.id);

        format!(
            "office-{}-{}-{}",
            ids().min().unwrap_or_default(),
            ids().max().unwrap_or_default(),
            self.notes.len()
        )
    }
}
