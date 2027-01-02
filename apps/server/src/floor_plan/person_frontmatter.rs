use serde::Deserialize;

use super::person::Person;

/// The `person` block of a markdown file's frontmatter, beside whatever else it holds.
#[derive(Debug, Clone, Deserialize)]
pub struct PersonFrontmatter {
    pub person: Option<Person>,
}
