use std::path::Path;

use super::company_facts::CompanyFacts;
use super::constants::{
    INTERNATIONAL_NAMES, UNKNOWN_COUNTRY, UNKNOWN_CURRENCY, UNKNOWN_LANGUAGE, UNKNOWN_TIME_ZONE, UNKNOWN_WEEKEND,
};
use super::country::Country;
use super::find_country::find_country;
use super::join_words::join_words;
use super::read_countries::read_countries;
use super::read_person_names::read_person_names;
use crate::workspace::office_config::OfficeConfig;

/// What `office.yml` says about the company, filled in from its country, and from the computer's own
/// `time_zone` where the file names no country. A company without a name goes by its office's
/// name, its GitHub organization, or else by the workspace's folder.
pub fn read_company_facts(
    config: &OfficeConfig,
    workspace_root: &Path,
    time_zone: Option<&str>,
) -> Result<CompanyFacts, String> {
    let said = &config.company;
    let countries = read_countries().map_err(|error| error.to_string())?;
    let country = find_country(countries, said.country.as_deref(), time_zone);
    let zone = said.time_zone.as_deref().or(match &country {
        Some(country) => time_zone
            .filter(|zone| country.time_zones.iter().any(|known| known == zone))
            .or_else(|| country.time_zones.first().map(String::as_str)),
        None => time_zone,
    });
    let mut all_names = read_person_names().map_err(|error| error.to_string())?;
    let part = country.as_ref().map_or(INTERNATIONAL_NAMES, |country| &country.names);
    let names = all_names
        .swap_remove(part)
        .ok_or_else(|| format!("the office has no {part} names"))?;
    let company = said
        .name
        .clone()
        .or_else(|| config.office.as_ref().and_then(|office| office.name.clone()))
        .or_else(|| config.sign_in.github_org.clone())
        .or_else(|| {
            workspace_root
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "the company".to_owned());
    let of_country =
        |read: fn(&Country) -> String, unknown: &str| country.as_ref().map_or_else(|| unknown.to_owned(), read);
    let country_name = of_country(|country| country.name.clone(), UNKNOWN_COUNTRY);

    Ok(CompanyFacts {
        company,
        market: said.market.clone().unwrap_or_else(|| country_name.clone()),
        country: country_name,
        language: said
            .language
            .clone()
            .unwrap_or_else(|| of_country(|country| join_words(&country.languages), UNKNOWN_LANGUAGE)),
        currency: said
            .currency
            .clone()
            .unwrap_or_else(|| of_country(|country| country.currency.clone(), UNKNOWN_CURRENCY)),
        time_zone: zone.unwrap_or(UNKNOWN_TIME_ZONE).to_owned(),
        weekend: said
            .weekend
            .clone()
            .unwrap_or_else(|| of_country(|country| join_words(&country.weekend), UNKNOWN_WEEKEND)),
        names,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::read_company_facts;
    use crate::company::company_facts::CompanyFacts;
    use crate::workspace::office_config::OfficeConfig;

    fn facts(config: &str, time_zone: Option<&str>) -> CompanyFacts {
        let config: OfficeConfig = serde_norway::from_str(&format!("coordinator: {{agent: pm}}\n{config}")).unwrap();

        read_company_facts(&config, Path::new("/work/example-shop"), time_zone).unwrap()
    }

    #[test]
    fn takes_everything_from_the_computers_time_zone_when_the_config_says_nothing() {
        let facts = facts("", Some("Asia/Kabul"));

        assert_eq!(facts.company, "example-shop");
        assert_eq!(facts.country, "Afghanistan");
        assert_eq!(facts.market, "Afghanistan");
        assert_eq!(facts.language, "Dari and Pashto");
        assert_eq!(facts.currency, "Afghan Afghani (AFN)");
        assert_eq!(facts.time_zone, "Asia/Kabul");
        assert_eq!(facts.weekend, "Thursday and Friday");
        assert!(!facts.names.male.contains(&"Orkhan".to_owned()));
    }

    #[test]
    fn takes_the_config_before_the_computer() {
        let facts = facts(
            "company: {name: Example, country: de, market: Austria, language: English, currency: US Dollar (USD)}",
            Some("Asia/Baku"),
        );

        assert_eq!(facts.company, "Example");
        assert_eq!(facts.country, "Germany");
        assert_eq!(facts.market, "Austria");
        assert_eq!(facts.language, "English");
        assert_eq!(facts.currency, "US Dollar (USD)");
        assert_eq!(facts.time_zone, "Europe/Berlin");
        assert_eq!(facts.weekend, "Saturday and Sunday");
    }

    #[test]
    fn says_so_plainly_when_nothing_tells_the_country() {
        let facts = facts("sign-in: {github-org: example-org}", Some("Etc/UTC"));

        assert_eq!(facts.company, "example-org");
        assert_eq!(facts.country, "the company's country");
        assert_eq!(facts.time_zone, "Etc/UTC");
        assert!(facts.names.female.contains(&"Maya".to_owned()));
    }
}
