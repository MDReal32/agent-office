use crate::setup::is_github_org::is_github_org;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;

/// Asks which GitHub organization's members may enter. It is kept in the workspace's `office.yml`,
/// since the workspace decides who may enter.
pub fn ask_github_org(prompter: &mut impl Prompter, saved: Option<&str>) -> Result<String, SetupError> {
    prompter.ask(
        Question {
            title: "GitHub organization",
            hint: "Who may enter: the members of one GitHub organization.",
        },
        saved.unwrap_or_default(),
        |answer| match answer {
            "" => Err("The organization is needed.".to_owned()),
            org if is_github_org(org) => Ok(org.to_owned()),
            _ => Err("Use the organization's login, as in its GitHub address.".to_owned()),
        },
    )
}
