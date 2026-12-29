use super::github_repository::GithubRepository;

/// What the owner's words for a repository stand for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundRepositories {
    One(Box<GithubRepository>),
    /// Several have the name, under different owners.
    Several(Vec<String>),
    /// None has the name. These are similar.
    None(Vec<String>),
}
