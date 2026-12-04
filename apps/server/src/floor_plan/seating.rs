use super::occupant::Occupant;

/// `arrived` is true when the occupant had no desk yet and was just given one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seating {
    pub occupant: Occupant,
    pub arrived: bool,
}
