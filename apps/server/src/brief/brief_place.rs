use std::path::PathBuf;
use std::sync::Arc;

use crate::company::company_facts::CompanyFacts;

/// A repository with a company brief of its own: the workspace, or one of a home's repositories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefPlace {
    pub name: String,
    pub root: PathBuf,
    pub company: Arc<CompanyFacts>,
}
