import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { MessageImage } from "@example-org/office-api";
import { Inject, Injectable } from "@nestjs/common";

import { CHAT_IMAGE_EXTENSION, CHAT_IMAGE_ID_PATTERN, CHAT_IMAGES_DIRECTORY, OFFICE_HISTORY_DIRECTORY } from "./const";
import { ChatImageNotFoundException } from "./exceptions/chat-image-not-found.exception";
import { mediaTypeOfImage } from "./utils/media-type-of-image";

/**
 * Keeps the images sent in the chat on disk, so the chat can name them by id and still show them
 * after a restart.
 */
@Injectable()
export class ChatImageStoreService {
  constructor(@Inject(OFFICE_HISTORY_DIRECTORY) private readonly directory: string) {}

  save({ mediaType, data }: MessageImage) {
    const bytes = Buffer.from(data, "base64");
    const imageId = `${createHash("sha256").update(bytes).digest("hex")}.${CHAT_IMAGE_EXTENSION[mediaType]}`;
    const directory = join(this.directory, CHAT_IMAGES_DIRECTORY);
    mkdirSync(directory, { recursive: true });
    writeFileSync(join(directory, imageId), bytes);

    return imageId;
  }

  read(imageId: string) {
    const mediaType = mediaTypeOfImage(imageId);
    const path = join(this.directory, CHAT_IMAGES_DIRECTORY, imageId);
    if (!CHAT_IMAGE_ID_PATTERN.test(imageId) || !mediaType || !existsSync(path)) {
      throw new ChatImageNotFoundException();
    }

    return { mediaType, bytes: readFileSync(path) };
  }
}
