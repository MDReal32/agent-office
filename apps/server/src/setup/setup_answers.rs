use crate::github::entrance::Entrance;
use crate::settings::saved_settings::SavedSettings;

/// What the person answered: the settings for the database, and what goes into `office.yml`. Only an
/// office home has a name of its own there.
pub struct SetupAnswers {
    pub settings: SavedSettings,
    pub office_name: Option<String>,
    pub entrance: Entrance,
}
