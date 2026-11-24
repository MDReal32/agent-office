/**
 * The image types Claude reads, and so the only ones a message to PM may carry.
 */
export const CHAT_IMAGE_MEDIA_TYPE = ["image/png", "image/jpeg", "image/gif", "image/webp"] as const;

export const MAX_MESSAGE_IMAGES = 4;

/**
 * The longest base64 text one image may be, kept under the five megabytes the Claude API takes per
 * image.
 */
export const MAX_IMAGE_DATA_LENGTH = 5 * 1024 * 1024;
