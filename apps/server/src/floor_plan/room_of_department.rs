use super::floor_plan_layout::FloorPlanLayout;

/// The room that holds a department, or None when no room lists it.
pub fn room_of_department<'a>(layout: &'a FloorPlanLayout, department: &str) -> Option<&'a str> {
    layout
        .rooms
        .iter()
        .find(|(_, departments)| departments.iter().any(|listed| listed == department))
        .map(|(room_id, _)| room_id.as_str())
}
