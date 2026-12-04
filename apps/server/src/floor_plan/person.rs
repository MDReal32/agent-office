use serde::{Deserialize, Serialize};

use super::gender::Gender;
use super::person_look::PersonLook;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub gender: Gender,
    pub look: PersonLook,
}
