use indexmap::IndexMap;

/// The workspace's rooms, by room id, each with the departments it holds, in the order they take
/// their desks there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FloorPlanLayout {
    pub rooms: IndexMap<String, Vec<String>>,
}
