import { CHAT_IMAGE_MEDIA_TYPE, MAX_IMAGE_DATA_LENGTH } from "@example-org/office-api";
import { z } from "zod";

export const messageImageSchema = z.object({
  mediaType: z.enum(CHAT_IMAGE_MEDIA_TYPE),
  data: z.base64().min(1).max(MAX_IMAGE_DATA_LENGTH)
});
