import { createHash } from "node:crypto";
import type { DatabaseSync } from "node:sqlite";

import type { ChatImageMediaType, MessageImage } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { DATABASE } from "../database/const";
import { CHAT_IMAGE_EXTENSION, CHAT_IMAGE_ID_PATTERN } from "./const";
import { ChatImageNotFoundException } from "./exceptions/chat-image-not-found.exception";
import { chatImageRowSchema } from "./schema/chat-image-row.schema";
import { mediaTypeOfImage } from "./utils/media-type-of-image";

/**
 * Keeps the images sent in the chat in the database, so the chat can name them by id and still show
 * them after a restart.
 */
@Injectable()
export class ChatImageStoreService {
  constructor(@Inject(DATABASE) private readonly database: DatabaseSync) {}

  save({ mediaType, data }: MessageImage) {
    return this.saveBytes(mediaType, Buffer.from(data, "base64"));
  }

  saveBytes(mediaType: ChatImageMediaType, bytes: Uint8Array) {
    const imageId = `${createHash("sha256").update(bytes).digest("hex")}.${CHAT_IMAGE_EXTENSION[mediaType]}`;
    this.database
      .prepare("INSERT INTO chat_images (id, media_type, bytes) VALUES (?, ?, ?) ON CONFLICT (id) DO NOTHING")
      .run(imageId, mediaType, bytes);

    return imageId;
  }

  read(imageId: string) {
    const mediaType = mediaTypeOfImage(imageId);
    const row = this.database.prepare("SELECT bytes FROM chat_images WHERE id = ?").get(imageId);
    if (!CHAT_IMAGE_ID_PATTERN.test(imageId) || !mediaType || !row) {
      throw new ChatImageNotFoundException();
    }

    return { mediaType, bytes: Buffer.from(chatImageRowSchema.parse(row).bytes) };
  }
}
