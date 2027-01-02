use crate::github::entrance::Entrance;
use crate::setup::located_workspace::LocatedWorkspace;
use crate::setup::prompter::Prompter;
use crate::setup::setup_answers::SetupAnswers;
use crate::setup::setup_error::SetupError;
use crate::setup::tone::Tone;
use crate::setup::write_config_value::write_config_value;
use crate::workspace::constants::OFFICE_KEY;

/// Writes the answers that belong into `office.yml`, and only those that changed.
pub fn write_office_config(
    prompter: &mut impl Prompter,
    workspace: &LocatedWorkspace,
    answers: &SetupAnswers,
) -> Result<(), SetupError> {
    let file = &workspace.layout.config_file;
    let office = workspace.office.clone().unwrap_or_default();
    if let Some(name) = answers
        .office_name
        .as_ref()
        .filter(|name| office.name.as_ref() != Some(name))
    {
        write_config_value(file, OFFICE_KEY, "name", name)?;
        prompter.say(Tone::Success, &format!("Named the office {name}"))?;
    }
    match &answers.entrance {
        Entrance::Owner(owner) if office.owner.as_ref() != Some(owner) => {
            write_config_value(file, OFFICE_KEY, "owner", owner)?;
            prompter.say(Tone::Success, &format!("Set {owner} as the only one who may enter"))
        }
        Entrance::Members(org) if workspace.github_org.as_ref() != Some(org) => {
            write_config_value(file, "sign-in", "github-org", org)?;
            let said = format!("Set {org} as the organization whose members may enter");
            prompter.say(Tone::Success, &said)
        }
        Entrance::Owner(_) | Entrance::Members(_) => Ok(()),
    }
}
