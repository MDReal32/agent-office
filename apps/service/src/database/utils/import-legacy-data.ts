import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { DatabaseSync } from "node:sqlite";

import { superadminRecordSchema } from "../../auth/schema/superadmin-record.schema";
import { SuperadminService } from "../../auth/superadmin.service";
import { ChatImageStoreService } from "../../history/chat-image-store.service";
import { OfficeHistoryService } from "../../history/office-history.service";
import { mediaTypeOfImage } from "../../history/utils/media-type-of-image";
import { LEGACY_DATA_FILES } from "../const";
import { agentSessionsRecordSchema } from "../legacy/agent-sessions-record.schema";
import { chatRecordSchema } from "../legacy/chat-record.schema";
import { pmSessionRecordSchema } from "../legacy/pm-session-record.schema";
import type { LegacyImport } from "../types/legacy-import";
import { parseJsonLine } from "./parse-json-line";
import { readJsonFile } from "./read-json-file";
import { runInTransaction } from "./run-in-transaction";

/**
 * Brings the files of the data folder the office used before its database into a new database, in one
 * transaction: the superadmin, the chat, the images and the saved session ids. A chat line or image
 * that can't be read is counted and left out; the folder itself is left as it was.
 */
export const importLegacyData = (database: DatabaseSync, directory: string) =>
  runInTransaction(database, () => {
    const history = new OfficeHistoryService(database);
    const images = new ChatImageStoreService(database);
    const result: LegacyImport = {
      superadmin: false,
      chatMessages: 0,
      images: 0,
      agentSessions: 0,
      pmSession: false,
      unreadable: 0
    };

    const superadmin = readJsonFile(join(directory, LEGACY_DATA_FILES.superadmin), superadminRecordSchema);
    if (superadmin) {
      new SuperadminService(database).claim(superadmin.login);
      result.superadmin = true;
    }

    const chatFile = join(directory, LEGACY_DATA_FILES.chat);
    const chatLines = existsSync(chatFile)
      ? readFileSync(chatFile, "utf8")
          .split("\n")
          .filter(line => line.trim())
      : [];
    for (const line of chatLines) {
      const message = chatRecordSchema.safeParse(parseJsonLine(line));
      if (!message.success) {
        result.unreadable += 1;
        continue;
      }
      history.appendChat(message.data);
      result.chatMessages += 1;
    }

    const imagesDirectory = join(directory, LEGACY_DATA_FILES.images);
    const imageFiles = existsSync(imagesDirectory) ? readdirSync(imagesDirectory) : [];
    for (const imageFile of imageFiles) {
      const mediaType = mediaTypeOfImage(imageFile);
      if (!mediaType) {
        result.unreadable += 1;
        continue;
      }
      images.saveBytes(mediaType, readFileSync(join(imagesDirectory, imageFile)));
      result.images += 1;
    }

    const pmSession = readJsonFile(join(directory, LEGACY_DATA_FILES.pmSession), pmSessionRecordSchema);
    if (pmSession) {
      history.writePmSessionId(pmSession.sessionId);
      result.pmSession = true;
    }

    const agentSessions =
      readJsonFile(join(directory, LEGACY_DATA_FILES.agentSessions), agentSessionsRecordSchema) ?? {};
    for (const [agentId, sessionId] of Object.entries(agentSessions)) {
      history.writeAgentSessionId(agentId, sessionId);
      result.agentSessions += 1;
    }

    return result;
  });
