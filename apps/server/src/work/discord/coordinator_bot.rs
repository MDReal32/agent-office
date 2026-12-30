use futures_util::FutureExt;
use tokio::sync::Notify;

use super::coordinator_listener::CoordinatorListener;
use super::discord_api::DiscordApi;
use super::discord_link::DiscordLink;
use super::ideas::idea_board::IdeaBoard;
use super::repeat_sending::repeat_sending;
use super::send_notes::send_notes;
use super::server::clean_on_request::clean_on_request;
use super::server::keep_server::keep_server;
use super::server::wait_for_server::wait_for_server;
use super::show_typing::show_typing;
use super::stay_connected::stay_connected;
use super::threads::hear_words::hear_words;
use super::threads::show_threads::show_threads;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::flow::work_tools::WorkTools;
use crate::work::service::work_service::WorkService;

/// The office's only bot, through which the owner and the office talk, and nobody else does. It keeps the
/// owner's server as the office needs it, cleans it when the owner asks, writes in its channels, shows
/// the agents' threads and the ideas there, and reads what the owner writes in all of them.
#[derive(Debug)]
pub struct CoordinatorBot {
    api: DiscordApi,
    link: DiscordLink,
    heard: Notify,
    board: IdeaBoard,
}

impl CoordinatorBot {
    pub fn new(http: reqwest::Client, address: &str, settings: DiscordSettings) -> Self {
        Self {
            api: DiscordApi::new(http, address, settings),
            link: DiscordLink::default(),
            heard: Notify::new(),
            board: IdeaBoard::default(),
        }
    }

    /// Carries messages both ways for as long as the office runs, beside its work, which never waits
    /// for it. On a server another office uses, it starts nothing until the owner said to take it over.
    pub async fn run(&self, work: &WorkService) {
        wait_for_server(&work.tools, &self.api.client, &self.api.settings.server_id).await;
        let listener = CoordinatorListener {
            work,
            api: &self.api,
            link: &self.link,
            heard: &self.heard,
            board: &self.board,
        };
        tokio::join!(
            stay_connected("coordinator", &self.api.client, &listener),
            send_notes(&work.tools, &self.api, &self.link),
            show_typing(work, &self.api, &self.link),
            repeat_sending("the owner's words in the server", &self.heard, || {
                hear_words(work, &self.api).boxed()
            }),
            repeat_sending("the ideas in Discord", &work.tools.ideas.changed, || {
                self.board.show(&work.tools, &self.api).boxed()
            }),
            self.tend_server(&work.tools)
        );
    }

    /// Prepares the server, then shows the threads, and keeps the server as the projects change and as
    /// the owner asks for a clean. Those two take turns, so they never change it at once.
    async fn tend_server(&self, tools: &WorkTools) {
        let (client, server_id) = (&self.api.client, &self.api.settings.server_id);
        keep_server(tools, client, server_id, &self.link).await;
        let follow_changes = async {
            loop {
                clean_on_request(tools, client, server_id).await;
                tokio::select! {
                    () = tools.server_outdated.notified() => keep_server(tools, client, server_id, &self.link).await,
                    () = tools.clean_asked.notified() => {}
                }
            }
        };

        tokio::select! {
            () = show_threads(tools, client, server_id) => {}
            () = follow_changes => {}
        }
    }
}
