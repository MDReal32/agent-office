use super::ask_about_server::ask_about_server;
use super::office_mark::OfficeMark;
use super::stay_off::stay_off;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Keeps the office off a server another office uses, and asks the owner in the office's chat what to
/// do.
pub async fn hold_back(
    tools: &WorkTools,
    client: &DiscordClient,
    server_id: &str,
    server_name: &str,
    office: &OfficeMark,
) -> Result<(), SendError> {
    stay_off(tools, client, server_id, office).await?;
    tracing::warn!(
        server = server_name,
        office = office.name,
        "another office uses the Discord server, so this one stays off Discord"
    );
    if let Err(error) = ask_about_server(tools, server_id, server_name, office) {
        tracing::error!(%error, "the owner can't be asked about the Discord server");
    }

    Ok(())
}
