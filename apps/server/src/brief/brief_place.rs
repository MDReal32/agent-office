use std::path::PathBuf;
use std::sync::Arc;

use crate::company::company_facts::CompanyFacts;

/// A repository with a company brief of its own: the workspace, or one of a home's repositories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefPlace {
    pub name: String,
    pub root: PathBuf,
    pub company: Arc<CompanyFacts>,
    /// Whether git must not see the brief. A home's repositories may be public, and their owner hasn't
    /// said that the company's plans and risks may be too.
    pub is_kept_out_of_git: bool,
}
