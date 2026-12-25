use indexmap::IndexMap;

use super::country::Country;

/// The country with the ISO 3166 code `office.yml` gives, or else the one the computer's time zone
/// belongs to. None when neither says, as on a server that runs in UTC.
pub fn find_country(
    mut countries: IndexMap<String, Country>,
    code: Option<&str>,
    time_zone: Option<&str>,
) -> Option<Country> {
    if let Some(code) = code {
        return countries.swap_remove(&code.to_ascii_uppercase());
    }
    let time_zone = time_zone?;

    countries
        .into_values()
        .find(|country| country.time_zones.iter().any(|known| known == time_zone))
}

#[cfg(test)]
mod tests {
    use super::find_country;
    use crate::company::read_countries::read_countries;

    fn found(code: Option<&str>, time_zone: Option<&str>) -> Option<String> {
        find_country(read_countries().unwrap(), code, time_zone).map(|country| country.name)
    }

    #[test]
    fn takes_the_code_before_the_time_zone() {
        assert_eq!(found(Some("af"), Some("Asia/Baku")).as_deref(), Some("Afghanistan"));
        assert_eq!(found(None, Some("Asia/Kabul")).as_deref(), Some("Afghanistan"));
        assert_eq!(found(None, Some("Asia/Calcutta")).as_deref(), Some("India"));
    }

    #[test]
    fn knows_no_country_without_either() {
        assert_eq!(found(None, Some("Etc/UTC")), None);
        assert_eq!(found(None, None), None);
        assert_eq!(found(Some("ZZ"), Some("Asia/Baku")), None);
    }
}
