/// Every country by its ISO 3166 code, from the Unicode CLDR and the tz database.
pub const COUNTRIES: &str = include_str!("../../company-facts/countries.yml");

/// First names people have in each part of the world, which `COUNTRIES` refers to.
pub const PERSON_NAMES: &str = include_str!("../../company-facts/person-names.yml");

/// The names given when the country isn't known.
pub const INTERNATIONAL_NAMES: &str = "international";

pub const NAME_VARIABLE: &str = "name";

pub const VARIABLE_START: &str = "{{";

pub const VARIABLE_END: &str = "}}";

pub const UNKNOWN_COUNTRY: &str = "the company's country";

pub const UNKNOWN_LANGUAGE: &str = "the customers' language";

pub const UNKNOWN_CURRENCY: &str = "the company's currency";

pub const UNKNOWN_TIME_ZONE: &str = "UTC";

pub const UNKNOWN_WEEKEND: &str = "Saturday and Sunday";
