import { MAX_IMAGE_DATA_LENGTH, type MessageImage } from "@example-org/office-api";

import { ChatImageError } from "./chat-image-error";
import { MAX_IMAGE_EDGE_PX } from "./const";
import { isChatImageMediaType } from "./is-chat-image-media-type";
import { readBase64 } from "./read-base64";
import { shrinkImage } from "./shrink-image";

/**
 * The image as it is sent to PM: unchanged when Claude reads it as it is, otherwise drawn again no
 * larger than Claude reads it.
 */
export const readMessageImage = async (file: File) => {
  const bitmap = await createImageBitmap(file).catch(() => {
    throw new ChatImageError(`${file.name || "This file"} is not an image the browser can open.`);
  });
  const scale = Math.min(1, MAX_IMAGE_EDGE_PX / Math.max(bitmap.width, bitmap.height));
  const fitting = scale === 1 && isChatImageMediaType(file.type) && file.size <= (MAX_IMAGE_DATA_LENGTH / 4) * 3;
  const blob = fitting ? file : await shrinkImage(bitmap, scale).finally(() => bitmap.close());
  if (fitting) {
    bitmap.close();
  }

  const data = await readBase64(blob);
  if (!isChatImageMediaType(blob.type) || data.length > MAX_IMAGE_DATA_LENGTH) {
    throw new ChatImageError(`${file.name || "This image"} is too large to send, even made smaller.`);
  }

  return { mediaType: blob.type, data } satisfies MessageImage;
};
