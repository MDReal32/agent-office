use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::constants::UNKNOWN_OWNER;
use crate::auth::constants::FOUNDER_DESK_PREFIX;
use crate::auth::superadmin_service::SuperadminService;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::work::owner::owner_place::OwnerPlace;

/// The owner's conversation with the coordinator as the office's chat shows it, wherever its messages
/// were written.
#[derive(Debug)]
pub struct OwnerChat {
    pub events: Arc<OfficeEventBus>,
    pub images: ChatImageStoreService,
    pub superadmin: SuperadminService,
    pub coordinator: String,
    /// The Discord server the owner is told things in as well, while the office is on one in this run.
    discord_server: Mutex<Option<String>>,
    /// The features the coordinator took on in the turn under way.
    new_features: Mutex<Vec<i64>>,
    /// Where the owner last wrote to the coordinator.
    place: Mutex<OwnerPlace>,
}

impl OwnerChat {
    pub fn new(
        events: Arc<OfficeEventBus>,
        images: ChatImageStoreService,
        superadmin: SuperadminService,
        coordinator: String,
    ) -> Self {
        Self {
            events,
            images,
            superadmin,
            coordinator,
            discord_server: Mutex::default(),
            new_features: Mutex::default(),
            place: Mutex::default(),
        }
    }

    /// Has notes for the owner wait for Discord after the chat showed them, which sends them to this
    /// server.
    pub fn join_discord(&self, server_id: &str) {
        *self.lock_discord_server() = Some(server_id.to_owned());
    }

    /// Has notes for the owner be shown in the chat alone, since Discord won't send them.
    pub fn leave_discord(&self) {
        *self.lock_discord_server() = None;
    }

    pub fn is_on_discord(&self) -> bool {
        self.lock_discord_server().is_some()
    }

    /// The Discord server the office is on in this run.
    pub fn discord_server(&self) -> Option<String> {
        self.lock_discord_server().clone()
    }

    pub fn say_as_owner(&self, text: &str, image_ids: &[String]) {
        let login = self.superadmin.find().unwrap_or_else(|error| {
            tracing::error!(error = error.message, "the superadmin can't be read");
            None
        });
        let login = login.as_deref().unwrap_or(UNKNOWN_OWNER);

        self.say(format!("{FOUNDER_DESK_PREFIX}{login}"), text, image_ids);
    }

    pub fn say_as_coordinator(&self, text: &str) {
        self.say(self.coordinator.clone(), text, &[]);
    }

    pub fn note_feature(&self, id: i64) {
        self.new_features
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(id);
    }

    /// The features taken on since this was last asked.
    pub fn take_new_features(&self) -> Vec<i64> {
        std::mem::take(&mut self.new_features.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn talk_in(&self, place: OwnerPlace) {
        *self.place.lock().unwrap_or_else(PoisonError::into_inner) = place;
    }

    pub fn place(&self) -> OwnerPlace {
        self.place.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn lock_discord_server(&self) -> MutexGuard<'_, Option<String>> {
        self.discord_server.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn say(&self, actor_id: String, text: &str, image_ids: &[String]) {
        self.events.publish(OfficeEvent::ChatMessage(ChatMessageEvent {
            actor_id,
            text: text.to_owned(),
            conversation_id: None,
            image_ids: (!image_ids.is_empty()).then(|| image_ids.to_vec()),
        }));
    }
}
