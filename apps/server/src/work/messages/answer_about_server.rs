use crate::work::discord::server::server_answer::ServerAnswer;
use crate::work::discord::server::server_choice::ServerChoice;
use crate::work::flow::work_tools::WorkTools;

/// Keeps the owner's answer about the Discord server the bot keeps off, in place of any earlier one,
/// wakes the bot to act on it, and answers what happens now.
pub fn answer_about_server(tools: &WorkTools, choice: ServerChoice) -> rusqlite::Result<String> {
    let Some(held) = tools.server_hold.held() else {
        return Ok("No Discord server waits for an answer, so nothing changes.".to_owned());
    };
    let answer = ServerAnswer {
        choice,
        office: held.office,
    };
    tools.store.set_value(&ServerAnswer::key(&held.server_id), &answer)?;
    tools.server_hold.answered.notify_one();
    let name = &answer.office.name;

    Ok(match choice {
        ServerChoice::ContinueHere => format!(
            "Okay, I'm taking the Discord server over. The channels of the office “{name}” move into the category “{name}”, with all their messages."
        ),
        ServerChoice::NewServer => format!(
            "Okay, I leave this Discord server alone. To give me a new one:\n\
            1. Make a new server in Discord.\n\
            2. Add my bot to it with this link: {}\n\
            3. Run `agent-office setup` and give it the new server's id.\n\
            4. Start the office again.",
            held.invitation
        ),
        ServerChoice::NotThisServer => "Okay, I stay off this Discord server and won't ask about it again. We talk here in the chat. To turn Discord back on, run `agent-office setup` with another server.".to_owned(),
    })
}
