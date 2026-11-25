import { MAX_MESSAGE_IMAGES } from "@example-org/office-api";
import { z } from "zod";

import { MAX_MESSAGE_LENGTH } from "../const";
import { messageImageSchema } from "./message-image.schema";

export const sendMessageSchema = z
  .object({
    text: z.string().trim().max(MAX_MESSAGE_LENGTH),
    images: z.array(messageImageSchema).max(MAX_MESSAGE_IMAGES).default([]),
    conversationId: z.string().min(1).nullable().default(null)
  })
  .refine(({ text, images }) => text.length > 0 || images.length > 0, {
    message: "a message needs text or an image"
  });
