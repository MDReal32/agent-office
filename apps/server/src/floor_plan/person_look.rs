use serde::{Deserialize, Serialize};

use super::hair_style::HairStyle;

/// How a person's figure is drawn, fixed in their agent file so they look the same on every visit.
/// Colours are `#rrggbb` hex strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonLook {
    pub skin: String,
    pub hair: HairStyle,
    pub hair_color: String,
    pub top: String,
    pub bottom: String,
    pub glasses: bool,
    pub beard: bool,
}
