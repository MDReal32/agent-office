use serde::Deserialize;

/// A founder's answer to one of the brief's questions, named by its text. An empty one takes an
/// earlier answer back.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefAnswer {
    pub question: String,
    pub answer: String,
}
