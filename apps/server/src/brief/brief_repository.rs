use serde::Serialize;

use super::brief_study::BriefStudy;

/// A repository to choose on the page, and how its brief stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BriefRepository {
    pub name: String,
    pub written: bool,
    pub study: BriefStudy,
}
