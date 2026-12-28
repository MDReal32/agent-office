use crate::workspace::company_config::CompanyConfig;

/// What a repository says about its company, with the gaps filled from the home. One that names a country
/// is left alone, since the home's language and money belong to the home's country.
pub fn fill_company_config(own: &CompanyConfig, home: &CompanyConfig) -> CompanyConfig {
    if own.country.is_some() {
        return own.clone();
    }

    let fill = |own: &Option<String>, home: &Option<String>| own.clone().or_else(|| home.clone());

    CompanyConfig {
        name: fill(&own.name, &home.name),
        country: home.country.clone(),
        market: fill(&own.market, &home.market),
        language: fill(&own.language, &home.language),
        currency: fill(&own.currency, &home.currency),
        time_zone: fill(&own.time_zone, &home.time_zone),
        weekend: fill(&own.weekend, &home.weekend),
    }
}
