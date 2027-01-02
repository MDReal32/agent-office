use serde::Serialize;

use super::brief_repository::BriefRepository;
use super::brief_study::BriefStudy;
use super::company_brief::CompanyBrief;

/// What the page shows of one repository's brief, whose file may not be there yet, and which others
/// there are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BriefOverview {
    pub repository: String,
    pub brief: Option<CompanyBrief>,
    pub study: BriefStudy,
    pub repositories: Vec<BriefRepository>,
}
