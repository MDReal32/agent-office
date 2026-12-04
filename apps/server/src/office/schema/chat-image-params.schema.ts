import { z } from "zod";

import { CHAT_IMAGE_ID_PATTERN } from "../../history/const";

export const chatImageParamsSchema = z.object({
  imageId: z.string().regex(CHAT_IMAGE_ID_PATTERN)
});
