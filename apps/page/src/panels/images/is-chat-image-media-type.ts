import { CHAT_IMAGE_MEDIA_TYPE, type ChatImageMediaType } from "@agent-office/api";

export const isChatImageMediaType = (type: string): type is ChatImageMediaType =>
  CHAT_IMAGE_MEDIA_TYPE.some(mediaType => mediaType === type);
