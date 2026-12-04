import type { DatabaseSync } from "node:sqlite";

import { type ChatMessageEvent, OFFICE_EVENT } from "@agent-office/api";
import { Inject, Injectable, Logger } from "@nestjs/common";

import { DATABASE } from "../database/const";
import { CHAT_HISTORY_LIMIT } from "./const";
import { chatMessageRowSchema } from "./schema/chat-message-row.schema";
import { sessionRowSchema } from "./schema/session-row.schema";

/**
 * Keeps in the database what a restart would otherwise lose: the chat, and the ids of PM's Claude Code
 * session and of each agent's the founder wrote to directly, so they are resumed.
 */
@Injectable()
export class OfficeHistoryService {
  private readonly logger = new Logger(OfficeHistoryService.name);

  constructor(@Inject(DATABASE) private readonly database: DatabaseSync) {}

  /**
   * The chat's last `CHAT_HISTORY_LIMIT` messages, deleting the older ones. A row that can't be read is
   * logged and left out.
   */
  readChat() {
    const rows = this.database
      .prepare("SELECT id, actor_id, text, conversation_id, image_ids FROM chat_messages ORDER BY id DESC LIMIT ?")
      .all(CHAT_HISTORY_LIMIT)
      .reverse();
    const oldest = rows[0];
    if (oldest) {
      this.database.prepare("DELETE FROM chat_messages WHERE id < ?").run(Number(oldest.id));
    }

    return rows.flatMap(row => this.toChatMessage(row));
  }

  appendChat(message: ChatMessageEvent) {
    this.database
      .prepare("INSERT INTO chat_messages (actor_id, text, conversation_id, image_ids) VALUES (?, ?, ?, ?)")
      .run(
        message.actorId,
        message.text,
        message.conversationId,
        message.imageIds ? JSON.stringify(message.imageIds) : null
      );
  }

  readPmSessionId() {
    const row = this.database.prepare("SELECT session_id FROM pm_session WHERE id = 1").get();

    return row ? sessionRowSchema.parse(row).session_id : null;
  }

  writePmSessionId(sessionId: string) {
    this.database
      .prepare(
        "INSERT INTO pm_session (id, session_id) VALUES (1, ?) ON CONFLICT (id) DO UPDATE SET session_id = excluded.session_id"
      )
      .run(sessionId);
  }

  readAgentSessionId(agentId: string) {
    const row = this.database.prepare("SELECT session_id FROM agent_sessions WHERE agent_id = ?").get(agentId);

    return row ? sessionRowSchema.parse(row).session_id : null;
  }

  writeAgentSessionId(agentId: string, sessionId: string) {
    this.database
      .prepare(
        "INSERT INTO agent_sessions (agent_id, session_id) VALUES (?, ?) ON CONFLICT (agent_id) DO UPDATE SET session_id = excluded.session_id"
      )
      .run(agentId, sessionId);
  }

  private toChatMessage(row: unknown) {
    const parsed = chatMessageRowSchema.safeParse(row);
    if (!parsed.success) {
      this.logger.warn({ message: "a chat message in the database can't be read, so it is left out", row });
      return [];
    }

    const { actor_id, text, conversation_id, image_ids } = parsed.data;
    const message: ChatMessageEvent = {
      type: OFFICE_EVENT.chatMessage,
      actorId: actor_id,
      text,
      conversationId: conversation_id
    };
    return [image_ids ? { ...message, imageIds: image_ids } : message];
  }
}
