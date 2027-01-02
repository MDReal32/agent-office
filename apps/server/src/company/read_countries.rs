use indexmap::IndexMap;

use super::constants::COUNTRIES;
use super::country::Country;

pub fn read_countries() -> Result<IndexMap<String, Country>, serde_norway::Error> {
    serde_norway::from_str(COUNTRIES)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::read_countries;
    use crate::company::read_person_names::read_person_names;

    #[test]
    fn every_country_is_whole_and_no_two_share_a_time_zone() {
        let names = read_person_names().unwrap();
        let mut time_zones = HashSet::new();

        for (code, country) in read_countries().unwrap() {
            assert_eq!(code.len(), 2, "{code}");
            assert!(!country.languages.is_empty(), "{code}");
            assert!(!country.weekend.is_empty(), "{code}");
            assert!(names.contains_key(&country.names), "{code}");
            assert!(!country.time_zones.is_empty(), "{code}");
            for time_zone in country.time_zones {
                assert!(time_zones.insert(time_zone.clone()), "{time_zone}");
            }
        }
    }
}
