use crate::settings::check_office_url::check_office_url;
use crate::settings::constants::DEFAULT_OFFICE_URL;
use crate::settings::saved_settings::SavedSettings;
use crate::settings::setting_key::SettingKey;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;

pub fn ask_office_url(prompter: &mut impl Prompter, saved: &SavedSettings) -> Result<String, SetupError> {
    prompter.ask(
        Question {
            title: "Office address",
            hint: "Where the office runs: it serves the page there, and GitHub sends people back there.",
        },
        saved
            .get(&SettingKey::OfficeUrl)
            .map_or(DEFAULT_OFFICE_URL, String::as_str),
        |answer| check_office_url(answer).map_err(str::to_owned),
    )
}
