use serde_json::{Value, json};

use super::channel_wish::ChannelWish;
use super::clean_report::CleanReport;
use super::clean_roles::clean_roles;
use super::constants::{ARCHIVE_CATEGORY, CATEGORY, HISTORY_LISTS, SERVER_PLACES};
use super::find_kept_channels::find_kept_channels;
use super::keep_clean_changes::keep_clean_changes;
use super::may_be_empty::may_be_empty;
use super::prepare_channel::prepare_channel;
use super::read_places::read_places;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Takes out of the owner's server what the office doesn't use. A channel that never had a message or a
/// post is deleted, and any other one moves into the archive with its messages and its own permissions.
/// Then each category left empty is deleted, the archive too, and so are the bare roles named for
/// colleagues that the office has no record of. A role on record that is still named for who had it
/// before gets the name of today. Threads, messages and what else the office uses stay as they are.
/// What Discord refuses goes into the report, and the rest goes on. When Discord can't be reached
/// or slows the bot down, the error comes back, and the next try ends the same, since what moved sits in
/// the archive by then. The report is the caller's, so what a try changed before it ended early stays
/// in it, and the next try adds to it. Each change is also kept with the owner's wish at once, so a
/// stop in the middle of a try loses none of them. What Discord refused before is asked for again, so
/// only the last try's refusals are left.
pub async fn clean_server(
    tools: &WorkTools,
    client: &DiscordClient,
    server_id: &str,
    report: &mut CleanReport,
) -> Result<(), SendError> {
    report.refused.clear();
    let mut places = read_places(&tools.store, server_id)?;
    let server = client.get(&format!("/guilds/{server_id}")).await?;
    let channels_path = format!("/guilds/{server_id}/channels");
    let channels = client.get(&channels_path).await?;
    let threads = client.get(&format!("/guilds/{server_id}/threads/active")).await?;
    let threads = threads["threads"].as_array().map(Vec::as_slice).unwrap_or_default();
    let kept = find_kept_channels(&places, &server, &channels);
    let is_kept = |place: &Value| kept.iter().any(|id| place["id"] == *id);

    let mut full = Vec::new();
    for channel in list(&channels).filter(|place| place["type"] != CATEGORY && !is_kept(place)) {
        match read_is_empty(client, channel, threads).await {
            Ok(true) => {
                if delete_place(client, channel, report).await? {
                    report.deleted_channels.push(name_of(channel));
                    keep_clean_changes(&tools.store, server_id, report)?;
                }
            }
            Ok(false) => full.push(channel),
            Err(SendError::Gone) => {}
            Err(error) => return Err(error),
        }
    }
    move_into_archive(tools, client, &channels, full, &mut places, report).await?;

    let cleaned = client.get(&channels_path).await?;
    let holds_channels = |category: &Value| list(&cleaned).any(|place| place["parent_id"] == category["id"]);
    let is_archive = |place: &Value| places.archive.as_ref().is_some_and(|archive| place["id"] == *archive);
    let empty: Vec<&Value> = list(&cleaned)
        .filter(|place| place["type"] == CATEGORY && !is_kept(place) && !is_archive(place) && !holds_channels(place))
        .collect();
    for category in empty {
        if delete_place(client, category, report).await? {
            report.deleted_categories.push(name_of(category));
            keep_clean_changes(&tools.store, server_id, report)?;
        }
    }
    delete_empty_archive(tools, client, &cleaned, &mut places, report).await?;

    clean_roles(tools, client, &places, report).await
}

fn list(channels: &Value) -> impl Iterator<Item = &Value> {
    channels.as_array().into_iter().flatten()
}

fn name_of(place: &Value) -> String {
    place["name"]
        .as_str()
        .or(place["id"].as_str())
        .unwrap_or_default()
        .to_owned()
}

/// Whether the channel never had a message or a post. Its history is read only when the list of channels
/// leaves it looking empty, and a list the bot may not read counts as holding something.
async fn read_is_empty(client: &DiscordClient, channel: &Value, threads: &[Value]) -> Result<bool, SendError> {
    if !may_be_empty(channel, threads) {
        return Ok(false);
    }
    let id = read_text(channel, "id")?;
    for list in HISTORY_LISTS.iter().filter(|list| list.is_for(channel)) {
        let answer = match client.get(&format!("/channels/{id}/{}", list.path)).await {
            Ok(answer) => Some(answer),
            Err(SendError::Forbidden(_) | SendError::Refused(_)) => None,
            Err(error) => return Err(error),
        };
        if !list.holds_nothing(answer.as_ref()) {
            return Ok(false);
        }
    }

    Ok(true)
}

/// Deletes a channel or a category, and answers whether it went now. One that was gone already needs
/// nothing, and a refusal goes into the report.
async fn delete_place(client: &DiscordClient, place: &Value, report: &mut CleanReport) -> Result<bool, SendError> {
    let id = read_text(place, "id")?;
    match client.delete(&format!("/channels/{id}")).await {
        Ok(_) => Ok(true),
        Err(SendError::Gone) => Ok(false),
        Err(error) => report.note_refusal(&name_of(place), error).map(|()| false),
    }
}

/// Moves the channels into the archive with one change each, which keeps their own permissions. The
/// archive is found as `put_channels_away` finds it, and made only when a channel isn't in it yet,
/// which the report remembers. When Discord doesn't take the archive, nothing moves.
async fn move_into_archive(
    tools: &WorkTools,
    client: &DiscordClient,
    channels: &Value,
    full: Vec<&Value>,
    places: &mut ServerPlaces,
    report: &mut CleanReport,
) -> Result<(), SendError> {
    let is_in = |channel: &Value, archive: Option<&str>| archive.is_some_and(|archive| channel["parent_id"] == archive);
    let outside: Vec<&Value> = full
        .into_iter()
        .filter(|channel| !is_in(channel, places.archive.as_deref()))
        .collect();
    if outside.is_empty() {
        return Ok(());
    }
    let archive = ChannelWish {
        kind: CATEGORY,
        name: ARCHIVE_CATEGORY,
        topic: "",
        known_id: places.archive.as_deref(),
        taken: &[],
    };
    let archive = match prepare_channel(client, &places.server_id, channels, archive).await {
        Ok(archive) => archive.id,
        Err(error) => return report.note_refusal(ARCHIVE_CATEGORY, error),
    };
    if !list(channels).any(|place| place["id"] == archive) {
        report.made_archive = true;
        keep_clean_changes(&tools.store, &places.server_id, report)?;
    }
    places.archive = Some(archive.clone());
    tools.store.set_value(SERVER_PLACES, places)?;

    let body = json!({ "parent_id": archive });
    for channel in outside.into_iter().filter(|channel| !is_in(channel, Some(&archive))) {
        let id = read_text(channel, "id")?;
        match client.patch(&format!("/channels/{id}"), &body).await {
            Ok(_) => {
                report.moved_channels.push(name_of(channel));
                keep_clean_changes(&tools.store, &places.server_id, report)?;
            }
            Err(SendError::Gone) => {}
            Err(error) => report.note_refusal(&name_of(channel), error)?,
        }
    }

    Ok(())
}

/// Deletes the archive once nothing is in it, and forgets it, so `put_channels_away` makes it again by
/// its name when it is needed. The report tells of it only when it was there before the clean, and not
/// when one of the clean's tries made it.
async fn delete_empty_archive(
    tools: &WorkTools,
    client: &DiscordClient,
    cleaned: &Value,
    places: &mut ServerPlaces,
    report: &mut CleanReport,
) -> Result<(), SendError> {
    let Some(archive) = places.archive.clone() else {
        return Ok(());
    };
    if list(cleaned).any(|place| place["parent_id"] == archive) {
        return Ok(());
    }
    if let Some(category) = list(cleaned).find(|place| place["id"] == archive) {
        match client.delete(&format!("/channels/{archive}")).await {
            Ok(_) if !report.made_archive => {
                report.deleted_categories.push(name_of(category));
                keep_clean_changes(&tools.store, &places.server_id, report)?;
            }
            Ok(_) | Err(SendError::Gone) => {}
            Err(error) => return report.note_refusal(&name_of(category), error),
        }
    }
    places.archive = None;
    tools.store.set_value(SERVER_PLACES, places)?;

    Ok(())
}
