use std::sync::Arc;

use uuid::Uuid;

use super::find_addressee::find_addressee;
use super::find_coordinated_repository::find_coordinated_repository;
use super::send_message::SendMessage;
use super::send_message_response::SendMessageResponse;
use crate::auth::superadmin_service::SuperadminService;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::history::save_message_image::save_message_image;
use crate::messages::message_image::MessageImage;
use crate::session::agent_conversations_service::AgentConversationsService;
use crate::session::mentionable_agent_ids::mentionable_agent_ids;
use crate::session::office_session_service::OfficeSessionService;
use crate::work::chat::constants::OFFICE_SOURCE;
use crate::work::owner::owner_place::OwnerPlace;
use crate::work::service::work_service::WorkService;

/// Hands each founder's message to the one it is for: PM, or a department agent directly, in the
/// agent's own conversation. What the owner writes to PM goes the way their Discord messages go, when
/// the office has work of its own. What is written to the coordinator of one of a home's repositories
/// goes to PM as a message about that repository, since PM alone talks with the founders.
#[derive(Debug)]
pub struct ChatService {
    pub floor_plan: Arc<FloorPlanService>,
    pub pm: Arc<OfficeSessionService>,
    pub agents: Arc<AgentConversationsService>,
    pub superadmin: Arc<SuperadminService>,
    pub work: Arc<WorkService>,
}

impl ChatService {
    pub fn send(&self, founder_desk_id: &str, message: &SendMessage) -> Result<SendMessageResponse, HttpException> {
        let text = message.trimmed_text();
        let plan = self.floor_plan.current();
        let conversation_id = message.conversation_id.as_deref();
        if let Some(repository) = conversation_id.and_then(|id| find_coordinated_repository(&plan, id)) {
            self.send_about(&repository, founder_desk_id, text, &message.images)?;
            return Ok(SendMessageResponse { conversation_id: None });
        }

        let agent_ids = mentionable_agent_ids(&plan);
        let agent_id = find_addressee(conversation_id, text, &agent_ids)?;
        match &agent_id {
            None if self.is_for_the_work(founder_desk_id)? => {
                self.hand_to_the_work(&OwnerPlace::General, text, &message.images)?
            }
            None => self.pm.send(founder_desk_id, text, &message.images)?,
            Some(agent_id) => self.agents.send(agent_id, founder_desk_id, text, &message.images)?,
        }

        Ok(SendMessageResponse {
            conversation_id: agent_id,
        })
    }

    fn is_for_the_work(&self, founder_desk_id: &str) -> Result<bool, HttpException> {
        Ok(!self.work.tools.config.projects.is_empty() && self.superadmin.owns_desk(founder_desk_id)?)
    }

    fn send_about(
        &self,
        repository: &str,
        founder_desk_id: &str,
        text: &str,
        images: &[MessageImage],
    ) -> Result<(), HttpException> {
        let named = format!("{repository}: {text}");
        if !self.is_for_the_work(founder_desk_id)? {
            return self.pm.send(founder_desk_id, &named, images);
        }
        let mut projects = self
            .work
            .tools
            .offices
            .iter()
            .filter(|(_, office)| office.name == repository);

        match (projects.next(), projects.next()) {
            (Some((project, _)), None) => self.hand_to_the_work(&OwnerPlace::Project(project.clone()), text, images),
            _ => self.hand_to_the_work(&OwnerPlace::General, &named, images),
        }
    }

    fn hand_to_the_work(&self, place: &OwnerPlace, text: &str, images: &[MessageImage]) -> Result<(), HttpException> {
        let store = &self.work.tools.chat.images;
        let image_ids = images
            .iter()
            .map(|image| save_message_image(store, image))
            .collect::<Result<Vec<_>, _>>()?;

        self.work
            .receive(&format!("{OFFICE_SOURCE}{}", Uuid::new_v4()), place, text, &image_ids)
            .map_err(internal_server_error)
    }
}
