use serde::Deserialize;

use super::research_finding::ResearchFinding;
use crate::validation::require_filled::require_filled;
use crate::validation::validate::Validate;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchFindings {
    pub findings: Vec<ResearchFinding>,
}

impl Validate for ResearchFindings {
    fn validate(&self) -> Result<(), String> {
        self.findings.iter().try_for_each(|finding| {
            require_filled("finding", finding.finding.trim())?;

            require_filled("source", finding.source.trim())
        })
    }
}
