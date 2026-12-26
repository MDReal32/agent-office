use super::attachment::Attachment;
use super::constants::PICTURE_SIZE;
use super::saved_pictures::SavedPictures;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::messages::constants::MAX_MESSAGE_IMAGES;
use crate::messages::read_image_type::read_image_type;
use crate::work::discord::discord_client::DiscordClient;

/// Keeps the pictures among a message's files where the office's chat finds them. Discord's addresses
/// for them run out after a while.
pub async fn save_pictures(
    client: &DiscordClient,
    images: &ChatImageStoreService,
    attachments: &[Attachment],
) -> SavedPictures {
    let mut saved = SavedPictures::default();
    for attachment in attachments {
        let kept = if saved.image_ids.len() < MAX_MESSAGE_IMAGES {
            save_picture(client, images, attachment).await
        } else {
            Err("a message takes no more pictures".to_owned())
        };
        match kept {
            Ok(image_id) => saved.image_ids.push(image_id),
            Err(reason) => {
                tracing::warn!(reason, "a file from Discord isn't taken");
                saved.unread.push(attachment.filename.clone());
            }
        }
    }

    saved
}

async fn save_picture(
    client: &DiscordClient,
    images: &ChatImageStoreService,
    attachment: &Attachment,
) -> Result<String, String> {
    if attachment.size > PICTURE_SIZE {
        return Err("it is too large".to_owned());
    }
    let bytes = client
        .download(&attachment.url, PICTURE_SIZE)
        .await
        .map_err(|error| error.to_string())?;
    let media_type = read_image_type(&bytes).ok_or("it is no picture")?;

    images.save(media_type, &bytes).map_err(|error| error.message)
}
