use super::constants::CHAT_IMAGE_HASH_LENGTH;
use crate::messages::chat_image_media_type::ChatImageMediaType;

/// The media type an image id names: an id is the SHA-256 of the image's bytes in lowercase hex and
/// its extension, so the same image is kept once and an id can only name an image. None for anything
/// else.
pub fn media_type_of_image(image_id: &str) -> Option<ChatImageMediaType> {
    let (hash, extension) = image_id.split_once('.')?;
    let is_hash = hash.len() == CHAT_IMAGE_HASH_LENGTH
        && hash
            .chars()
            .all(|digit| digit.is_ascii_digit() || ('a'..='f').contains(&digit));
    if !is_hash {
        return None;
    }

    ChatImageMediaType::ALL
        .into_iter()
        .find(|media_type| media_type.extension() == extension)
}

#[cfg(test)]
mod tests {
    use super::media_type_of_image;
    use crate::messages::chat_image_media_type::ChatImageMediaType;

    #[test]
    fn reads_the_media_type_of_a_hash_and_an_image_extension_only() {
        let hash = "a".repeat(64);

        assert_eq!(
            media_type_of_image(&format!("{hash}.jpg")),
            Some(ChatImageMediaType::Jpeg)
        );
        assert_eq!(media_type_of_image(&format!("{hash}.exe")), None);
        assert_eq!(media_type_of_image(&format!("{}.png", "A".repeat(64))), None);
        assert_eq!(media_type_of_image("../secret.png"), None);
    }
}
