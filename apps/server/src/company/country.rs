use serde::Deserialize;

/// `languages` are its official ones, the most spoken first, and `names` the part of the world in
/// the person names whose first names people have there.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Country {
    pub name: String,
    pub languages: Vec<String>,
    pub currency: String,
    pub weekend: Vec<String>,
    pub names: String,
    pub time_zones: Vec<String>,
}
