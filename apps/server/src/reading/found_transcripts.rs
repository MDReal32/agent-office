use super::builder_transcript::BuilderTranscript;

/// The builder transcripts of the office's clones, and how many of the clones' transcripts couldn't be
/// read.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct FoundTranscripts {
    pub transcripts: Vec<BuilderTranscript>,
    pub unreadable: usize,
}
