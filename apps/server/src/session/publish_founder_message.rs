use super::founder_message::FounderMessage;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::history::save_message_image::save_message_image;

/// Says the founder's message from their own desk in the conversation it was written to, keeping
/// its images and naming them by id.
pub fn publish_founder_message(
    events: &OfficeEventBus,
    images: &ChatImageStoreService,
    message: &FounderMessage,
) -> Result<(), HttpException> {
    let image_ids = message
        .images
        .iter()
        .map(|image| save_message_image(images, image))
        .collect::<Result<Vec<_>, _>>()?;
    events.publish(OfficeEvent::ChatMessage(ChatMessageEvent {
        actor_id: message.founder_desk_id.clone(),
        text: message.text.clone(),
        conversation_id: message.conversation_id.clone(),
        image_ids: (!image_ids.is_empty()).then_some(image_ids),
    }));

    Ok(())
}
