pub const MAX_MESSAGE_IMAGES: usize = 4;

/// The longest base64 text one image may be, kept under the five megabytes the Claude API takes per
/// image.
pub const MAX_IMAGE_DATA_LENGTH: usize = 5 * 1024 * 1024;

pub const MAX_MESSAGE_LENGTH: usize = 20_000;
