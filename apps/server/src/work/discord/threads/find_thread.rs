use serde_json::{Value, json};

use super::constants::{PUBLIC_THREAD, THREAD_BOOK, THREAD_NAME_LIMIT, THREAD_REST};
use super::thread_book::ThreadBook;
use super::thread_mirror::ThreadMirror;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;

/// The feature's thread, a new one for a feature that has none yet, or None when it needs none: the
/// owner deleted it, or the feature was over before Discord was there.
pub async fn find_thread(
    mirror: &ThreadMirror<'_>,
    book: &mut ThreadBook,
    feature: &Feature,
) -> Result<Option<String>, SendError> {
    if let Some(known) = book.threads.get(&feature.id) {
        return Ok(known.clone());
    }
    if matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled) {
        return Ok(None);
    }
    let name = name_thread(feature);
    let made = if book.making == Some(feature.id) {
        find_made_thread(mirror, &name).await?
    } else {
        None
    };
    let thread_id = match made {
        Some(thread_id) => thread_id,
        None => {
            book.making = Some(feature.id);
            mirror.tools.store.set_value(THREAD_BOOK, book)?;
            make_thread(mirror, &name).await?
        }
    };
    book.threads.insert(feature.id, Some(thread_id.clone()));
    book.making = None;
    mirror.tools.store.set_value(THREAD_BOOK, book)?;

    Ok(Some(thread_id))
}

fn name_thread(feature: &Feature) -> String {
    let title = feature.title.split_whitespace().collect::<Vec<_>>().join(" ");

    format!("#{} {title}", feature.id)
        .chars()
        .take(THREAD_NAME_LIMIT)
        .collect()
}

async fn make_thread(mirror: &ThreadMirror<'_>, name: &str) -> Result<String, SendError> {
    let body = json!({ "name": name, "type": PUBLIC_THREAD, "auto_archive_duration": THREAD_REST });
    let path = format!("/channels/{}/threads", mirror.channel_id);

    read_text(&mirror.client.post(&path, &body).await?, "id")
}

/// The newest thread of this name, which was made although no answer said so.
async fn find_made_thread(mirror: &ThreadMirror<'_>, name: &str) -> Result<Option<String>, SendError> {
    let path = format!("/guilds/{}/threads/active", mirror.places.server_id);
    let answer = mirror.client.get(&path).await?;
    let id_of = |thread: &Value| thread["id"].as_str().and_then(|id| id.parse::<u64>().ok());

    Ok(answer["threads"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|thread| thread["parent_id"] == mirror.channel_id && thread["name"] == name)
        .filter_map(id_of)
        .max()
        .map(|id| id.to_string()))
}
