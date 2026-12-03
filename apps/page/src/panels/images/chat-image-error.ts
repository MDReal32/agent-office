/**
 * An image the founder picked that can't be sent, with the reason in words to show under the field.
 */
export class ChatImageError extends Error {
  override readonly name = "ChatImageError";
}
