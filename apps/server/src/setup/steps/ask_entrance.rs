use super::ask_github_org::ask_github_org;
use super::ask_office_owner::ask_office_owner;
use crate::github::entrance::Entrance;
use crate::setup::located_workspace::LocatedWorkspace;
use crate::setup::prompter::Prompter;
use crate::setup::setup_error::SetupError;

/// Asks who may enter: an office home's owner, or a workspace's GitHub organization.
pub fn ask_entrance(prompter: &mut impl Prompter, located: &LocatedWorkspace) -> Result<Entrance, SetupError> {
    match &located.office {
        Some(office) => ask_office_owner(prompter, office.owner.as_deref()).map(Entrance::Owner),
        None => ask_github_org(prompter, located.github_org.as_deref()).map(Entrance::Members),
    }
}
