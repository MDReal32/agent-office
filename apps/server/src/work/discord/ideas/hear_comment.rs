use crate::work::discord::discord_message::DiscordMessage;
use crate::work::discord::pictures::saved_pictures::SavedPictures;
use crate::work::discord::server::constants::SERVER_PLACES;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::discord::threads::name_tags::name_tags;
use crate::work::flow::step_error::StepError;
use crate::work::ideas::idea::Idea;
use crate::work::ideas::idea_state::IdeaState;
use crate::work::owner::owner_place::OwnerPlace;
use crate::work::service::work_service::WorkService;

/// Does what the owner's comment under an idea asks for. While the idea is open it is about the idea,
/// and once it was turned down it says why. After that the coordinator goes by it as by any other
/// message.
pub fn hear_comment(
    work: &WorkService,
    idea: &Idea,
    message: &DiscordMessage,
    pictures: &SavedPictures,
) -> Result<(), StepError> {
    let tools = &work.tools;
    let places: ServerPlaces = tools.store.value(SERVER_PLACES)?.unwrap_or_default();
    let (text, _) = name_tags(message, &places);
    let text = text.trim();
    let is_about_idea = match idea.state {
        IdeaState::Open | IdeaState::Dropped => true,
        IdeaState::Approved => idea.feature_id.is_none(),
        IdeaState::Rejected => idea.reason.is_none(),
    };
    if !is_about_idea {
        let feature = idea
            .feature_id
            .map(|id| format!(", which is #{id} now"))
            .unwrap_or_default();
        let to_coordinator = format!("Under the idea “{}”{feature}: {}", idea.title, pictures.complete(text));
        let place = OwnerPlace::Project(idea.project.clone());
        let source_id = format!("discord-{}", message.id);
        work.receive(&source_id, &place, &to_coordinator, &pictures.image_ids)?;
    }

    Ok(tools.ideas.comment(idea.id, &pictures.mention(text), &message.id)?)
}
