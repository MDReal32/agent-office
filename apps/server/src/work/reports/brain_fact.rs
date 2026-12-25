use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BrainFact {
    pub text: String,
    /// Whether nothing in the repository says so in as many words.
    pub is_guess: bool,
}
