use futures_util::FutureExt;
use tokio::sync::Notify;

use super::coordinator_listener::CoordinatorListener;
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::repeat_sending::repeat_sending;
use super::send_notes::send_notes;
use super::stay_connected::stay_connected;
use super::threads::hear_words::hear_words;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::service::work_service::WorkService;

/// The bot through which the owner and the office talk in direct messages, and nobody else does. It also
/// reads what the owner writes in the tasks' threads.
#[derive(Debug)]
pub struct CoordinatorBot {
    api: DiscordApi,
    link: DiscordLink,
    heard: Notify,
}

impl CoordinatorBot {
    pub fn new(http: reqwest::Client, address: &str, settings: DiscordSettings) -> Self {
        Self {
            api: DiscordApi::new(http, address, settings),
            link: DiscordLink::default(),
            heard: Notify::new(),
        }
    }

    /// Carries messages both ways for as long as the office runs, beside its work, which never waits
    /// for it.
    pub async fn run(&self, work: &WorkService) {
        let listener = CoordinatorListener {
            work,
            api: &self.api,
            link: &self.link,
            heard: &self.heard,
        };
        tokio::join!(
            stay_connected("coordinator", &self.api.client, &listener),
            send_notes(&work.tools, &self.api, &self.link),
            repeat_sending("the owner's words in the threads", &self.heard, || {
                hear_words(work, &self.api).boxed()
            })
        );
    }
}
