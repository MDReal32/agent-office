use crate::settings::saved_settings::SavedSettings;

/// What the person answered: the settings for the database, and the organization for `office.yml`.
pub struct SetupAnswers {
    pub settings: SavedSettings,
    pub github_org: String,
}
