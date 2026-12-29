use super::constants::SERVER_QUESTION;
use super::office_mark::OfficeMark;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Asks the owner what to do about a server another office uses, once for each server and office, also
/// across restarts.
pub fn ask_about_server(
    tools: &WorkTools,
    server_id: &str,
    server_name: &str,
    office: &OfficeMark,
) -> rusqlite::Result<()> {
    let key = format!("{SERVER_QUESTION}{server_id}:{}", office.id);
    if tools.store.value::<i64>(&key)?.is_some() {
        return Ok(());
    }
    let name = &office.name;
    tools.tell_owner(OwnerNote::question(
        &key,
        format!(
            "The Discord server “{server_name}” is used by the office “{name}”. I changed and posted nothing there, and I stay off Discord until you answer. Write one of these:\n\
            - “continue here”: I take the server over. That office's channels move into a category “{name}” with all their messages, and I make my own beside them.\n\
            - “new server”: I leave this server alone and tell you how to give me a new one.\n\
            - “not this server”: I stay off this server and we talk only here."
        ),
    ));

    tools.store.set_value(&key, &tools.clock.now())
}
