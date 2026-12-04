use std::sync::{Arc, Mutex, PoisonError};

use axum::http::StatusCode;

use super::activity_context::ActivityContext;
use super::activity_memory::ActivityMemory;
use super::hook_activity::HookActivity;
use super::is_kept_activity_event::is_kept_activity_event;
use super::remember_said_texts::remember_said_texts;
use super::to_activity_events::to_activity_events;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::messages::message_image::MessageImage;

/// Shows the work of every Claude Code session in the workspace, not only the office's own: what the
/// hooks report is drawn at the same desks. Arrivals, the sessions' conversations and their plans are
/// kept for pages that connect later; the rest is sent live only.
#[derive(Debug)]
pub struct ActivityService {
    floor_plan: Arc<FloorPlanService>,
    events: Arc<OfficeEventBus>,
    images: ChatImageStoreService,
    memory: Mutex<ActivityMemory>,
}

impl ActivityService {
    /// `chat` is the chat as the history kept it, so what a session said before a restart isn't said
    /// again.
    pub fn new(
        floor_plan: Arc<FloorPlanService>,
        events: Arc<OfficeEventBus>,
        images: ChatImageStoreService,
        chat: &[ChatMessageEvent],
    ) -> Self {
        Self {
            floor_plan,
            events,
            images,
            memory: Mutex::new(ActivityMemory {
                said: remember_said_texts(chat),
                ..ActivityMemory::default()
            }),
        }
    }

    pub fn record(&self, activity: &HookActivity) -> Result<(), HttpException> {
        let mut memory = self.memory.lock().unwrap_or_else(PoisonError::into_inner);
        let save_image = |image: &MessageImage| {
            let bytes = image
                .decode()
                .ok_or_else(|| HttpException::new(StatusCode::BAD_REQUEST, "an image's data must be base64"))?;
            self.images.save(image.media_type, &bytes)
        };
        let mut context = ActivityContext {
            seat_agent: &|agent_name| self.floor_plan.seat(agent_name),
            seat_session: &|desk_id| self.floor_plan.seat_session(desk_id),
            save_image: &save_image,
            memory: &mut memory,
        };
        for event in to_activity_events(activity, &mut context)? {
            if is_kept_activity_event(&event) {
                self.events.publish(event);
            } else {
                self.events.publish_live(event);
            }
        }

        Ok(())
    }
}
