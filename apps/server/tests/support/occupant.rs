use serde_json::Value;

pub fn occupant<'a>(floor_plan: &'a Value, id: &str) -> Option<&'a Value> {
    floor_plan["occupants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|occupant| occupant["id"] == id)
}
