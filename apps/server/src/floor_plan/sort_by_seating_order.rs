use super::floor_plan_layout::FloorPlanLayout;
use super::occupant::Occupant;

/// Sorts occupants so each department in a shared room sits together, in the order the layout lists
/// them, keeping everyone else in the order they came.
pub fn sort_by_seating_order(layout: &FloorPlanLayout, occupants: &mut [Occupant]) {
    let seating_order: Vec<&str> = layout.rooms.values().flatten().map(String::as_str).collect();
    occupants.sort_by_key(|occupant| {
        occupant
            .department
            .as_deref()
            .and_then(|department| seating_order.iter().position(|listed| *listed == department))
            .unwrap_or(seating_order.len())
    });
}
