use super::chat_image_media_type::ChatImageMediaType;

/// The type of an image by its first bytes, since a file's name may say something else. None for
/// anything Claude doesn't read.
pub fn read_image_type(bytes: &[u8]) -> Option<ChatImageMediaType> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(ChatImageMediaType::Png);
    }
    if bytes.starts_with(b"\xff\xd8\xff") {
        return Some(ChatImageMediaType::Jpeg);
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(ChatImageMediaType::Gif);
    }
    let is_webp = bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP");

    is_webp.then_some(ChatImageMediaType::Webp)
}

#[cfg(test)]
mod tests {
    use super::read_image_type;
    use crate::messages::chat_image_media_type::ChatImageMediaType;

    #[test]
    fn goes_by_the_first_bytes() {
        assert_eq!(read_image_type(b"\x89PNG\r\n\x1a\n..."), Some(ChatImageMediaType::Png));
        assert_eq!(
            read_image_type(b"RIFF\x10\0\0\0WEBPVP8 "),
            Some(ChatImageMediaType::Webp)
        );
        assert_eq!(read_image_type(b"RIFF\x10\0\0\0WAVEfmt "), None);
        assert_eq!(read_image_type(b"<svg>"), None);
        assert_eq!(read_image_type(b""), None);
    }
}
