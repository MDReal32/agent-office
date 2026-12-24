use std::sync::{Arc, Mutex, PoisonError};

use super::activity_context::ActivityContext;
use super::activity_memory::ActivityMemory;
use super::constants::SESSION_SILENCE_LIMIT;
use super::end_session_work::end_session_work;
use super::hook_activity::HookActivity;
use super::is_kept_activity_event::is_kept_activity_event;
use super::note_session_work::note_session_work;
use super::remember_said_texts::remember_said_texts;
use super::to_activity_events::to_activity_events;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::history::save_message_image::save_message_image;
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
        let save_image = |image: &MessageImage| save_message_image(&self.images, image);
        let mut context = ActivityContext {
            seat_agent: &|agent_name| self.floor_plan.seat(agent_name),
            seat_session: &|desk_id| self.floor_plan.seat_session(desk_id),
            clear_session: &|desk_id| self.floor_plan.clear_desk(desk_id),
            save_image: &save_image,
            memory: &mut memory,
        };
        let events = to_activity_events(activity, &mut context)?;
        note_session_work(activity.session_id(), &events, &mut memory.work);
        for event in events {
            if is_kept_activity_event(&event) {
                self.events.publish_from_outside(event);
            } else {
                self.events.publish_live(event);
            }
        }

        Ok(())
    }

    /// Ends the work of every session that has reported nothing for `SESSION_SILENCE_LIMIT`.
    pub fn end_silent_sessions(&self) {
        let mut memory = self.memory.lock().unwrap_or_else(PoisonError::into_inner);
        let silent: Vec<String> = memory
            .work
            .iter()
            .filter(|(_, session)| session.heard_at.elapsed() >= SESSION_SILENCE_LIMIT)
            .map(|(session_id, _)| session_id.clone())
            .collect();
        for session_id in silent {
            for event in end_session_work(&session_id, &mut memory) {
                self.events.publish_live(event);
            }
        }
    }
}
