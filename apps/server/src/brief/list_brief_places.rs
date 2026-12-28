use std::path::Path;
use std::sync::Arc;

use super::brief_place::BriefPlace;
use super::fill_company_config::fill_company_config;
use crate::company::company_facts::CompanyFacts;
use crate::company::read_company_facts::read_company_facts;
use crate::workspace::company_config::CompanyConfig;
use crate::workspace::home_offices::HomeOffices;
use crate::workspace::office_config::OfficeConfig;

/// Every repository that has a brief: a home's, in the order of its file, or else the workspace, whose
/// company is `company`. A home's repository says itself what company it is of, and where it doesn't, the
/// home's `config` does, but for the name: that is the repository's.
pub fn list_brief_places(
    home: &HomeOffices,
    config: &OfficeConfig,
    workspace_root: &Path,
    company: &Arc<CompanyFacts>,
    time_zone: Option<&str>,
) -> Result<Vec<BriefPlace>, String> {
    if home.offices.is_empty() {
        return Ok(vec![BriefPlace {
            name: company.company.clone(),
            root: workspace_root.to_path_buf(),
            company: company.clone(),
            is_kept_out_of_git: false,
        }]);
    }

    home.offices
        .iter()
        .map(|office| {
            let mut own = office.config.clone();
            own.company = CompanyConfig {
                name: Some(own.company.name.clone().unwrap_or_else(|| office.name.clone())),
                ..fill_company_config(&own.company, &config.company)
            };

            Ok(BriefPlace {
                name: office.name.clone(),
                root: office.root.clone(),
                company: Arc::new(read_company_facts(&own, &office.root, time_zone)?),
                is_kept_out_of_git: true,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use super::list_brief_places;
    use crate::company::read_company_facts::read_company_facts;
    use crate::workspace::home_offices::HomeOffices;
    use crate::workspace::office_config::OfficeConfig;
    use crate::workspace::repository_office::RepositoryOffice;

    fn config(company: &str) -> OfficeConfig {
        serde_norway::from_str(&format!("coordinator: {{agent: coordinator}}\ncompany: {company}")).unwrap()
    }

    #[test]
    fn takes_the_company_a_repository_names_before_the_homes() {
        let home_config = config("{name: Example Office, country: AZ, currency: Manat}");
        let time_zone = Some("Asia/Baku");
        let office = |name: &str, company: &str| {
            Arc::new(RepositoryOffice {
                name: name.to_owned(),
                root: PathBuf::from("/home/repos").join(name),
                coordinator_desk: name.to_owned(),
                config: config(company),
            })
        };
        let home = HomeOffices {
            offices: vec![office("shop", "{}"), office("blog", "{name: Tea Blog, country: DE}")],
            ..HomeOffices::default()
        };
        let company = Arc::new(read_company_facts(&home_config, Path::new("/home"), time_zone).unwrap());

        let places = list_brief_places(&home, &home_config, Path::new("/home"), &company, time_zone).unwrap();

        let told: Vec<_> = places
            .iter()
            .map(|place| {
                let company = &place.company;
                (
                    company.company.as_str(),
                    company.market.as_str(),
                    company.currency.as_str(),
                )
            })
            .collect();
        assert_eq!(told[0], ("shop", "Azerbaijan", "Manat"));
        assert_eq!((told[1].0, told[1].1), ("Tea Blog", "Germany"));
        assert_ne!(told[1].2, "Manat", "another country's money isn't the home's");
    }
}
