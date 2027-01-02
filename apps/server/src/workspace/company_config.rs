use serde::Deserialize;

/// What a workspace says about its company, for the agents the office ships. `country` is an ISO 3166
/// code. The office works out whatever is left out, from the country or the computer it runs on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct CompanyConfig {
    pub name: Option<String>,
    pub country: Option<String>,
    pub market: Option<String>,
    pub language: Option<String>,
    pub currency: Option<String>,
    pub time_zone: Option<String>,
    pub weekend: Option<String>,
}
