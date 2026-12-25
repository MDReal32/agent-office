/// The brain's headings, in their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrainSection {
    Vision,
    Taste,
    Architecture,
    Decisions,
    NeverDoThis,
    Lessons,
}

impl BrainSection {
    pub const ALL: [Self; 6] = [
        Self::Vision,
        Self::Taste,
        Self::Architecture,
        Self::Decisions,
        Self::NeverDoThis,
        Self::Lessons,
    ];

    pub fn heading(self) -> &'static str {
        match self {
            Self::Vision => "Vision",
            Self::Taste => "Taste",
            Self::Architecture => "Architecture",
            Self::Decisions => "Decisions",
            Self::NeverDoThis => "Never do this",
            Self::Lessons => "Lessons from rejections",
        }
    }
}
