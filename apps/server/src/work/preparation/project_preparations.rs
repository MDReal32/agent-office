use std::collections::BTreeMap;

use super::project_preparation::ProjectPreparation;

/// How far each project is prepared, by its name.
pub type ProjectPreparations = BTreeMap<String, ProjectPreparation>;
