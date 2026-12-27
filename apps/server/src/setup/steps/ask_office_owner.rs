use crate::github::is_github_login::is_github_login;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;

/// Asks for the owner of an office home, who alone may enter: its repositories may belong to
/// different organizations.
pub fn ask_office_owner(prompter: &mut impl Prompter, saved: Option<&str>) -> Result<String, SetupError> {
    prompter.ask(
        Question {
            title: "Your GitHub username",
            hint: "The office's owner, and the only one who may enter it.",
        },
        saved.unwrap_or_default(),
        |answer| match answer {
            "" => Err("Your username is needed.".to_owned()),
            owner if is_github_login(owner) => Ok(owner.to_owned()),
            _ => Err("Use your username, as in your GitHub address.".to_owned()),
        },
    )
}
