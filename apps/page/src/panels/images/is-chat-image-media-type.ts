import { CHAT_IMAGE_MEDIA_TYPE, type ChatImageMediaType } from "@example-org/office-api";

export const isChatImageMediaType = (type: string): type is ChatImageMediaType =>
  CHAT_IMAGE_MEDIA_TYPE.some(mediaType => mediaType === type);
