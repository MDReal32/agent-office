use serde::Serialize;

use super::brief_study::BriefStudy;
use super::company_brief::CompanyBrief;

/// What the page shows of the brief, whose file may not be there yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BriefOverview {
    pub brief: Option<CompanyBrief>,
    pub study: BriefStudy,
}
