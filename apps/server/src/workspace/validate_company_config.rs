use super::company_config::CompanyConfig;
use crate::company::find_country::find_country;
use crate::company::read_countries::read_countries;
use crate::validation::require_filled::require_filled;

pub fn validate_company_config(company: &CompanyConfig) -> Result<(), String> {
    for (field, value) in [
        ("company.name", &company.name),
        ("company.market", &company.market),
        ("company.language", &company.language),
        ("company.currency", &company.currency),
        ("company.time-zone", &company.time_zone),
        ("company.weekend", &company.weekend),
    ] {
        if let Some(value) = value {
            require_filled(field, value)?;
        }
    }
    let Some(code) = &company.country else {
        return Ok(());
    };
    let countries = read_countries().map_err(|error| error.to_string())?;
    if find_country(countries, Some(code), None).is_none() {
        return Err("company.country: must be a country's two-letter code, such as DE".to_owned());
    }

    Ok(())
}
