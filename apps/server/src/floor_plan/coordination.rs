use serde::Serialize;

/// What somebody coordinates: the repository of that name, or the office itself. The master coordinator
/// stands above the coordinators of a home's repositories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Coordination {
    pub repository: Option<String>,
    pub is_master: bool,
}
