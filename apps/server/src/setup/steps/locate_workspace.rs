use std::path::Path;

use crate::setup::find_new_workspace_root::find_new_workspace_root;
use crate::setup::located_workspace::LocatedWorkspace;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;
use crate::setup::tone::Tone;
use crate::workspace::find_office_layout::find_office_layout;
use crate::workspace::load_office_config::load_office_config;
use crate::workspace::office_layout::OfficeLayout;
use crate::workspace::workspace_error::WorkspaceError;

const CONFIRM_CHOICES: [&str; 2] = ["Yes", "No"];

const YES: usize = 0;

/// The workspace setup runs in: the nearest one with an `office.yml`, or, when there is none and the
/// owner agrees, a new one at the root of the git checkout or Node monorepo setup runs in, or the
/// folder itself.
pub async fn locate_workspace(
    prompter: &mut impl Prompter,
    start_directory: &Path,
) -> Result<LocatedWorkspace, SetupError> {
    match find_office_layout(start_directory) {
        Ok(layout) => {
            let config = load_office_config(&layout.config_file)?;
            prompter.say(Tone::Info, &format!("Workspace: {}", layout.root.display()))?;

            return Ok(LocatedWorkspace {
                layout,
                is_new: false,
                office: config.office,
                github_org: config.sign_in.github_org,
            });
        }
        Err(WorkspaceError::NotFound(_)) => {}
        Err(error) => return Err(error.into()),
    }

    let root = find_new_workspace_root(start_directory).await;
    let hint = format!("No office here yet. Setup would make {} its workspace.", root.display());
    let question = Question {
        title: "Set up an office here?",
        hint: &hint,
    };
    if prompter.choose(question, &CONFIRM_CHOICES, YES)? != YES {
        return Err(SetupError::Stopped);
    }

    Ok(LocatedWorkspace {
        layout: OfficeLayout::of_workspace(&root),
        is_new: true,
        office: None,
        github_org: None,
    })
}
