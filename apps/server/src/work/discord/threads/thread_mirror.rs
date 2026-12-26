use tokio::sync::Mutex;

use super::constants::THREAD_BOOK;
use super::find_lost_word::find_lost_word;
use super::find_thread::find_thread;
use super::send_word::send_word;
use super::thread_book::ThreadBook;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::prepare_webhook::prepare_webhook;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::discord::server::webhook::Webhook;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::talk_message::TalkMessage;

/// Shows in the owner's server what is said in the features' threads, each word once and in order.
#[derive(Debug)]
pub struct ThreadMirror<'a> {
    pub tools: &'a WorkTools,
    pub client: &'a DiscordClient,
    pub places: &'a ServerPlaces,
    pub channel_id: &'a str,
    pub webhook: Mutex<Option<Webhook>>,
}

impl ThreadMirror<'_> {
    /// Shows everything that isn't there yet.
    pub async fn show(&self) -> Result<(), SendError> {
        let store = &self.tools.store;
        let mut book: ThreadBook = store.value(THREAD_BOOK)?.unwrap_or_default();
        if book.channel_id != self.channel_id {
            book = ThreadBook {
                channel_id: self.channel_id.to_owned(),
                shown: book.shown,
                ..ThreadBook::default()
            };
        }
        for message in self.tools.talk.store.messages_after(book.shown)? {
            if message.discord_id.is_none() {
                self.show_word(&mut book, &message).await?;
            }
            book.shown = message.id;
            book.sending = None;
            store.set_value(THREAD_BOOK, &book)?;
        }

        Ok(())
    }

    async fn show_word(&self, book: &mut ThreadBook, message: &TalkMessage) -> Result<(), SendError> {
        let Some(feature) = self.tools.store.feature(message.feature_id)? else {
            return Ok(());
        };
        let Some(thread_id) = find_thread(self, book, &feature).await? else {
            return Ok(());
        };
        let discord_id = match self.deliver(book, message, &thread_id).await {
            Ok(discord_id) => discord_id,
            Err(SendError::Gone) => {
                book.threads.insert(feature.id, None);
                return Ok(());
            }
            Err(SendError::Refused(reason)) => {
                tracing::warn!(reason, "a word is left out of its thread in Discord");
                return Ok(());
            }
            Err(error) => return Err(error),
        };

        Ok(self
            .tools
            .talk
            .store
            .change_message(message.id, |message| message.discord_id = Some(discord_id))?)
    }

    /// Sends a word, unless it got there before and only the answer was lost. A webhook that is turned
    /// away is looked up anew once, since the owner may have deleted it.
    async fn deliver(
        &self,
        book: &mut ThreadBook,
        message: &TalkMessage,
        thread_id: &str,
    ) -> Result<String, SendError> {
        loop {
            let (webhook, is_new) = self.webhook().await?;
            let lost = if book.sending == Some(message.id) {
                find_lost_word(self, &webhook, message, thread_id).await?
            } else {
                None
            };
            if let Some(discord_id) = lost {
                return Ok(discord_id);
            }
            book.sending = Some(message.id);
            self.tools.store.set_value(THREAD_BOOK, book)?;

            match send_word(self, &webhook, message, thread_id).await {
                Err(SendError::Forbidden(reason)) => {
                    *self.webhook.lock().await = None;
                    if is_new {
                        return Err(SendError::Forbidden(reason));
                    }
                }
                sent => return sent,
            }
        }
    }

    /// The webhook to speak through, and whether it was only just looked up.
    async fn webhook(&self) -> Result<(Webhook, bool), SendError> {
        let mut kept = self.webhook.lock().await;
        if let Some(webhook) = &*kept {
            return Ok((webhook.clone(), false));
        }
        let webhook = prepare_webhook(self.client, self.channel_id).await?;
        *kept = Some(webhook.clone());

        Ok((webhook, true))
    }
}
