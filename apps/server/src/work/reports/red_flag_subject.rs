use serde::Deserialize;

/// What the owner must know of before anything else in a release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RedFlagSubject {
    SigningIn,
    Payments,
    StoredData,
    Permissions,
}

impl RedFlagSubject {
    /// How a warning about it begins, by which the release knows it again.
    pub const fn heading(self) -> &'static str {
        match self {
            Self::SigningIn => "Touches signing in",
            Self::Payments => "Touches payments",
            Self::StoredData => "Touches stored data",
            Self::Permissions => "Touches permissions",
        }
    }
}
