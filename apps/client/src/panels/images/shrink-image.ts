import { ChatImageError } from "./chat-image-error";
import { RESIZED_IMAGE_QUALITY, RESIZED_IMAGE_TYPE } from "./const";

/**
 * Draws the image again at `scale` of its size, as WebP where the browser can write it and PNG where
 * it can't.
 */
export const shrinkImage = async (bitmap: ImageBitmap, scale: number) => {
  const canvas = new OffscreenCanvas(
    Math.max(1, Math.round(bitmap.width * scale)),
    Math.max(1, Math.round(bitmap.height * scale))
  );
  const context = canvas.getContext("2d");
  if (!context) {
    throw new ChatImageError("This browser can't draw the image to make it smaller.");
  }

  context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  return canvas.convertToBlob({ type: RESIZED_IMAGE_TYPE, quality: RESIZED_IMAGE_QUALITY });
};
