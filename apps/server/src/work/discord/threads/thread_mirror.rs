use indexmap::IndexMap;
use tokio::sync::Mutex;

use super::constants::THREAD_BOOK;
use super::find_lost_word::find_lost_word;
use super::find_thread::find_thread;
use super::send_word::send_word;
use super::thread_book::ThreadBook;
use super::thread_line::ThreadLine;
use super::thread_of::ThreadOf;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::prepare_webhook::prepare_webhook;
use crate::work::discord::server::read_places::read_places;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::discord::server::webhook::Webhook;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::talk_message::TalkMessage;

/// Shows in the owner's server what is said in the features' threads, each word once and in order.
#[derive(Debug)]
pub struct ThreadMirror<'a> {
    pub tools: &'a WorkTools,
    pub client: &'a DiscordClient,
    pub server_id: &'a str,
    /// The webhook of each channel, since one speaks only in its own.
    pub webhooks: Mutex<IndexMap<String, Webhook>>,
}

impl ThreadMirror<'_> {
    /// Shows everything that isn't there yet, up to a word whose task has no message to put it under yet.
    pub async fn show(&self) -> Result<(), SendError> {
        let store = &self.tools.store;
        let mut book: ThreadBook = store.value(THREAD_BOOK)?.unwrap_or_default();
        if book.server_id != self.server_id {
            book = ThreadBook {
                server_id: self.server_id.to_owned(),
                shown: book.shown,
                ..ThreadBook::default()
            };
        }
        let places = read_places(store, self.server_id)?;
        for message in self.tools.talk.store.messages_after(book.shown)? {
            if message.discord_id.is_none() && !self.show_word(&places, &mut book, &message).await? {
                self.tools.outgoing.notify_one();
                return Ok(());
            }
            book.shown = message.id;
            book.sending = None;
            store.set_value(THREAD_BOOK, &book)?;
        }

        Ok(())
    }

    /// Answers whether the word is done with, shown or not.
    async fn show_word(
        &self,
        places: &ServerPlaces,
        book: &mut ThreadBook,
        message: &TalkMessage,
    ) -> Result<bool, SendError> {
        let Some(feature) = self.tools.store.feature(message.feature_id)? else {
            return Ok(true);
        };
        let thread_id = match find_thread(self, places, book, &feature).await? {
            ThreadOf::Open(thread_id) => thread_id,
            ThreadOf::Never => return Ok(true),
            ThreadOf::Later => return Ok(false),
        };
        let Some(channel_id) = places.channel_of_project(&feature.project) else {
            return Ok(true);
        };
        let line = ThreadLine {
            places,
            channel_id,
            thread_id: &thread_id,
        };
        let discord_id = match self.deliver(book, message, &line).await {
            Ok(discord_id) => discord_id,
            Err(SendError::Gone) => {
                book.threads.insert(feature.id, None);
                return Ok(true);
            }
            Err(SendError::Refused(reason)) => {
                tracing::warn!(reason, "a word is left out of its thread in Discord");
                return Ok(true);
            }
            Err(error) => return Err(error),
        };

        self.tools
            .talk
            .store
            .change_message(message.id, |message| message.discord_id = Some(discord_id))?;

        Ok(true)
    }

    /// Sends a word, unless it got there before and only the answer was lost. A webhook that is turned
    /// away is looked up anew once, since the owner may have deleted it.
    async fn deliver(
        &self,
        book: &mut ThreadBook,
        message: &TalkMessage,
        line: &ThreadLine<'_>,
    ) -> Result<String, SendError> {
        loop {
            let (webhook, is_new) = self.webhook(line.channel_id).await?;
            let lost = if book.sending == Some(message.id) {
                find_lost_word(self, &webhook, message, line.thread_id).await?
            } else {
                None
            };
            if let Some(discord_id) = lost {
                return Ok(discord_id);
            }
            book.sending = Some(message.id);
            self.tools.store.set_value(THREAD_BOOK, book)?;

            match send_word(self, &webhook, message, line).await {
                Err(SendError::Forbidden(reason)) => {
                    self.webhooks.lock().await.shift_remove(line.channel_id);
                    if is_new {
                        return Err(SendError::Forbidden(reason));
                    }
                }
                sent => return sent,
            }
        }
    }

    /// The webhook to speak through in a channel's threads, and whether it was only just looked up.
    async fn webhook(&self, channel_id: &str) -> Result<(Webhook, bool), SendError> {
        let mut kept = self.webhooks.lock().await;
        if let Some(webhook) = kept.get(channel_id) {
            return Ok((webhook.clone(), false));
        }
        let webhook = prepare_webhook(self.client, channel_id).await?;
        kept.insert(channel_id.to_owned(), webhook.clone());

        Ok((webhook, true))
    }
}
