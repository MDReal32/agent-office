use super::constants::EARLIER_OFFICE;
use super::is_office_topic::is_office_topic;
use super::office_mark::OfficeMark;
use super::read_mark::read_mark;
use super::read_own_mark::read_own_mark;
use super::read_places::read_places;
use super::server_user::ServerUser;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Which office uses the server, as the marks in its channels' topics tell, without changing anything
/// there. A server without a mark is free for an office that has a record of it, and for any office
/// while no channel has a topic an office writes. Otherwise an earlier office used it.
pub async fn read_server_user(
    tools: &WorkTools,
    client: &DiscordClient,
    server_id: &str,
) -> Result<ServerUser, SendError> {
    let server_name = read_text(&client.get(&format!("/guilds/{server_id}")).await?, "name")?;
    let channels = client.get(&format!("/guilds/{server_id}/channels")).await?;
    let topics: Vec<&str> = channels
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|channel| channel["topic"].as_str())
        .collect();
    let marks: Vec<OfficeMark> = topics.iter().copied().filter_map(read_mark).collect();
    let own = read_own_mark(tools)?;
    if let Some(office) = marks.iter().find(|mark| mark.id != own.id) {
        return Ok(ServerUser::Other {
            server_name,
            office: office.clone(),
        });
    }
    if !marks.is_empty() {
        return Ok(ServerUser::Ours);
    }
    let has_record = !read_places(&tools.store, server_id)?.is_empty();
    if has_record || !topics.iter().copied().any(is_office_topic) {
        return Ok(ServerUser::Free);
    }

    Ok(ServerUser::Other {
        server_name,
        office: OfficeMark {
            name: EARLIER_OFFICE.to_owned(),
            id: String::new(),
        },
    })
}
