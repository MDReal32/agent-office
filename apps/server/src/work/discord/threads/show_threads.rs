use futures_util::FutureExt;
use tokio::sync::Mutex;

use super::thread_mirror::ThreadMirror;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::repeat_sending::repeat_sending;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::flow::work_tools::WorkTools;

/// Keeps the threads in the owner's server up to date for as long as the office runs.
pub async fn show_threads(tools: &WorkTools, client: &DiscordClient, places: &ServerPlaces) {
    let Some(channel_id) = &places.tasks_channel else {
        return;
    };
    let mirror = ThreadMirror {
        tools,
        client,
        places,
        channel_id,
        webhook: Mutex::default(),
    };

    repeat_sending("the threads in Discord", &tools.talk.spoken, || mirror.show().boxed()).await;
}
