/// A rule a builder checks its work against before every pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrainRule {
    /// Such as `R12`, by which a report names it.
    pub id: String,
    pub text: String,
}
