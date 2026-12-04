import type { ChatImageMediaType } from "@agent-office/api";

import { CHAT_IMAGE_EXTENSION } from "../const";

export const mediaTypeOfImage = (imageId: string) =>
  Object.entries(CHAT_IMAGE_EXTENSION).find(([, extension]) => imageId.endsWith(`.${extension}`))?.[0] as
    | ChatImageMediaType
    | undefined;
