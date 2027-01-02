use super::occupant::Occupant;

/// `arrived` is true when the occupant had no desk yet and was just given one. `made_room` is the
/// visitor whose desk was taken away for it, when the office had no room for one more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seating {
    pub occupant: Occupant,
    pub arrived: bool,
    pub made_room: Option<String>,
}
