use super::person_names::PersonNames;

/// What the office knows of the company it works for. `market` is where its customers are, and
/// `names` are first names people have where the company works from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanyFacts {
    pub company: String,
    pub country: String,
    pub market: String,
    pub language: String,
    pub currency: String,
    pub time_zone: String,
    pub weekend: String,
    pub names: PersonNames,
}
