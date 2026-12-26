use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepOutcome {
    Finished,
    /// The agent stopped because the office told it to save.
    Saved,
    /// The agent can do nothing more before its question is answered.
    Waiting,
    /// The agent can't go on; its note says why.
    Stuck,
}
