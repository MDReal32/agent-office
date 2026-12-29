use super::ask_about_server::ask_about_server;
use super::office_mark::OfficeMark;
use crate::work::flow::work_tools::WorkTools;

/// Keeps the office off a server another office uses: nothing waits for Discord any more, and the owner
/// is asked in the office's chat what to do.
pub fn hold_back(tools: &WorkTools, server_id: &str, server_name: &str, office: &OfficeMark) {
    tools.chat.leave_discord();
    tracing::warn!(
        server = server_name,
        office = office.name,
        "another office uses the Discord server, so this one stays off Discord"
    );
    if let Err(error) = ask_about_server(tools, server_id, server_name, office) {
        tracing::error!(%error, "the owner can't be asked about the Discord server");
    }
}
