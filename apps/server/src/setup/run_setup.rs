use super::constants::{CLAUDE_SETTINGS_FILE, PLUGIN_INSTALL_COMMAND};
use super::enable_office_plugin::enable_office_plugin;
use super::find_setting_overrides::find_setting_overrides;
use super::office_source::OfficeSource;
use super::pick_starting_agents::pick_starting_agents;
use super::prompter::Prompter;
use super::setup_context::SetupContext;
use super::setup_error::SetupError;
use super::steps::ask_settings::ask_settings;
use super::steps::install_office_locally::install_office_locally;
use super::steps::locate_workspace::locate_workspace;
use super::steps::save_answers::save_answers;
use super::tone::Tone;
use super::write_starting_agents::write_starting_agents;
use crate::company::read_company_facts::read_company_facts;
use crate::launch::read_workspace_settings::read_workspace_settings;
use crate::workspace::load_office_config::load_office_config;

const CHECKOUT_START_COMMAND: &str = "agent-office start";

const HOME_START_COMMAND: &str = "agent-office --multirepo";

/// `agent-office setup`: finds the workspace, or makes one with the owner's agreement, and asks for
/// each setting with the saved answer filled in. Only once everything is answered and checked does it
/// write anything: the settings, the starting agents, the office's plugin, and the office itself as a
/// dev dependency when it runs from its npm package, except in an office home, which
/// is no package. Answers how to start the office.
pub async fn run_setup(prompter: &mut impl Prompter, context: &SetupContext) -> Result<String, SetupError> {
    let located = locate_workspace(prompter, &context.start_directory).await?;
    let saved = read_workspace_settings(&located.layout.database_file)?;
    let answers = ask_settings(prompter, context, &saved, &located).await?;
    save_answers(prompter, &located, &answers).await?;

    let config = load_office_config(&located.layout.config_file)?;
    let workspace_root = &located.layout.workspace_root;
    let company = read_company_facts(&config, workspace_root, context.time_zone.as_deref())
        .map_err(SetupError::StartingAgents)?;
    let agents_path = &config.agents;
    let written = write_starting_agents(
        &workspace_root.join(agents_path),
        &company,
        &pick_starting_agents(&config),
    )?;
    for (file_name, is_written) in written {
        if is_written {
            prompter.say(Tone::Success, &format!("Wrote {file_name} to {agents_path}"))?;
        } else {
            prompter.say(Tone::Info, &format!("Kept the workspace's own {file_name}"))?;
        }
    }
    if enable_office_plugin(workspace_root, &context.office_source)? {
        let said = format!("Enabled the office's plugin in {CLAUDE_SETTINGS_FILE}");
        prompter.say(Tone::Success, &said)?;
        let said = format!(
            "To see your own Claude Code sessions in the office, run `{PLUGIN_INSTALL_COMMAND}` in the workspace once. Everyone who works there does so on their own machine."
        );
        prompter.say(Tone::Info, &said)?;
    }

    let start_command = match context.office_source {
        OfficeSource::Package if located.layout.is_home() => {
            prompter.say(
                Tone::Info,
                "An office home needs no package: the office is started with the command that set it up.",
            )?;
            HOME_START_COMMAND.to_owned()
        }
        OfficeSource::Package => install_office_locally(prompter, workspace_root, &context.environment).await?,
        OfficeSource::Checkout(_) => {
            prompter.say(
                Tone::Info,
                "The office runs from a checkout of its repository, so it isn't installed into the workspace.",
            )?;
            CHECKOUT_START_COMMAND.to_owned()
        }
    };
    for variable in find_setting_overrides(&context.environment) {
        let said = format!("{variable} is set in the environment and overrides the saved setting.");
        prompter.say(Tone::Warning, &said)?;
    }

    Ok(format!("Start the office with `{start_command}` in the workspace."))
}
