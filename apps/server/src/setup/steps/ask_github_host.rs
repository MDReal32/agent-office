use crate::settings::check_github_host::check_github_host;
use crate::settings::constants::DEFAULT_GITHUB_HOST;
use crate::settings::saved_settings::SavedSettings;
use crate::settings::setting_key::SettingKey;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;

pub fn ask_github_host(prompter: &mut impl Prompter, saved: &SavedSettings) -> Result<String, SetupError> {
    prompter.ask(
        Question {
            title: "GitHub host",
            hint: "People sign in with GitHub: github.com, or the host of a GitHub Enterprise Server.",
        },
        saved
            .get(&SettingKey::GithubHost)
            .map_or(DEFAULT_GITHUB_HOST, String::as_str),
        |answer| check_github_host(answer).map_err(str::to_owned),
    )
}
