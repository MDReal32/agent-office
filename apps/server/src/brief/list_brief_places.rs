use std::path::Path;
use std::sync::Arc;

use super::brief_place::BriefPlace;
use crate::company::company_facts::CompanyFacts;
use crate::workspace::home_offices::HomeOffices;

/// Every repository that has a brief: a home's, in the order of its file, or else the workspace. What the
/// office knows of the company is the home's, under the name of the product the repository holds.
pub fn list_brief_places(home: &HomeOffices, workspace_root: &Path, company: &Arc<CompanyFacts>) -> Vec<BriefPlace> {
    if home.offices.is_empty() {
        return vec![BriefPlace {
            name: company.company.clone(),
            root: workspace_root.to_path_buf(),
            company: company.clone(),
            is_kept_out_of_git: false,
        }];
    }

    home.offices
        .iter()
        .map(|office| BriefPlace {
            name: office.name.clone(),
            root: office.root.clone(),
            company: Arc::new(CompanyFacts {
                company: office
                    .config
                    .company
                    .name
                    .clone()
                    .unwrap_or_else(|| office.name.clone()),
                ..company.as_ref().clone()
            }),
            is_kept_out_of_git: true,
        })
        .collect()
}
