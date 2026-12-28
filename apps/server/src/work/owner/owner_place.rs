use serde::{Deserialize, Serialize};

/// Where the owner and the coordinator talk about something. The office's chat shows all of it in one
/// conversation, while Discord has a channel for each.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OwnerPlace {
    /// The office itself, or several projects.
    #[default]
    General,
    /// One project alone.
    Project(String),
    /// Between the owner and the coordinator's bot alone.
    Direct,
}

impl OwnerPlace {
    pub fn project(&self) -> Option<&str> {
        match self {
            Self::Project(project) => Some(project),
            Self::General | Self::Direct => None,
        }
    }

    /// Its name among the office's kept values.
    pub fn key(&self) -> String {
        match self {
            Self::General => "general".to_owned(),
            Self::Project(project) => format!("project:{project}"),
            Self::Direct => "direct".to_owned(),
        }
    }
}
