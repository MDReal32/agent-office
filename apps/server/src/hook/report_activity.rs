use super::constants::HOOK_KEY_VARIABLE;
use super::hook_error::HookError;
use super::pick_activity::pick_activity;
use super::pick_prompt_images::pick_prompt_images;
use super::pick_said_text::pick_said_text;
use super::post_activity::post_activity;
use super::read_hook_input::read_hook_input;
use crate::settings::check_office_url::check_office_url;

/// `agent-office hook`: reports the event Claude Code gave the hook to the office at `office_url`,
/// which is on this machine, since prompts and replies never leave it.
pub async fn report_activity(office_url: &str) -> Result<(), HookError> {
    let office_url = check_office_url(office_url).map_err(HookError::Address)?;
    let hook_key = std::env::var(HOOK_KEY_VARIABLE)
        .ok()
        .filter(|hook_key| !hook_key.is_empty())
        .ok_or(HookError::Key)?;
    let hook_input = read_hook_input()?;
    let mut activity = pick_activity(&hook_input);
    activity.extend(pick_said_text(&hook_input).map_err(HookError::Transcript)?);
    activity.extend(pick_prompt_images(&hook_input).await.map_err(HookError::Transcript)?);

    post_activity(&office_url, &hook_key, &activity).await
}
