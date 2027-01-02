/// Who may enter the office with GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrance {
    /// The members of an organization.
    Members(String),
    /// One user alone: an office home's repositories belong to different people and organizations, so
    /// none of those can speak for the whole office.
    Owner(String),
}
