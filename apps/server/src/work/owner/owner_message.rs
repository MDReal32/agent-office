use super::note_kind::NoteKind;
use super::owner_note::OwnerNote;
use super::owner_place::OwnerPlace;

/// One message to the owner, made of everything that may go out now in one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerMessage {
    pub place: OwnerPlace,
    pub notes: Vec<OwnerNote>,
    pub text: String,
    /// What was too long for it.
    pub rest: Option<String>,
}

impl OwnerMessage {
    /// Whether it only repeats what the owner is reading in the office.
    pub fn is_echo(&self) -> bool {
        self.notes.iter().all(|note| note.quote.is_some())
    }

    /// Whether it calls the owner, in a channel they may not be looking at: a release waits for them,
    /// only they can answer, or production is down.
    pub fn is_call(&self) -> bool {
        self.notes.iter().any(|note| {
            matches!(
                note.kind,
                NoteKind::ProductionDown | NoteKind::Question | NoteKind::Release
            )
        })
    }

    /// The pictures of the office's chat to show with it.
    pub fn image_ids(&self) -> Vec<String> {
        self.notes.iter().flat_map(|note| note.image_ids.clone()).collect()
    }

    /// The features it took on.
    pub fn feature_ids(&self) -> Vec<i64> {
        self.notes.iter().flat_map(|note| note.feature_ids.clone()).collect()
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
