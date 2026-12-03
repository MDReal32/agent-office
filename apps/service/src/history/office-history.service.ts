import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { ChatMessageEvent } from "@example-org/office-api";
import { Inject, Injectable, Logger } from "@nestjs/common";

import {
  AGENT_SESSIONS_FILE,
  CHAT_HISTORY_FILE,
  CHAT_HISTORY_LIMIT,
  OFFICE_HISTORY_DIRECTORY,
  PM_SESSION_FILE
} from "./const";
import { agentSessionsRecordSchema } from "./schema/agent-sessions-record.schema";
import { chatRecordSchema } from "./schema/chat-record.schema";
import { pmSessionRecordSchema } from "./schema/pm-session-record.schema";

/**
 * Keeps on disk what a restart would otherwise lose: the chat, one message per line, and the ids of
 * PM's Claude Code session and of each agent's the founder wrote to directly, so they are resumed.
 */
@Injectable()
export class OfficeHistoryService {
  private readonly logger = new Logger(OfficeHistoryService.name);

  constructor(@Inject(OFFICE_HISTORY_DIRECTORY) private readonly directory: string) {}

  /**
   * The chat's last `CHAT_HISTORY_LIMIT` messages, cutting the file down to them. A line that can't
   * be read, such as one a crash cut short, is logged and left out.
   */
  readChat() {
    const path = join(this.directory, CHAT_HISTORY_FILE);
    if (!existsSync(path)) {
      return [];
    }

    const lines = readFileSync(path, "utf8")
      .split("\n")
      .filter(line => line.trim());
    const messages = lines.flatMap(line => this.parseChatLine(line)).slice(-CHAT_HISTORY_LIMIT);
    if (messages.length < lines.length) {
      writeFileSync(path, messages.map(message => `${JSON.stringify(message)}\n`).join(""));
    }

    return messages;
  }

  appendChat(message: ChatMessageEvent) {
    mkdirSync(this.directory, { recursive: true });
    appendFileSync(join(this.directory, CHAT_HISTORY_FILE), `${JSON.stringify(message)}\n`);
  }

  readPmSessionId() {
    const path = join(this.directory, PM_SESSION_FILE);
    if (!existsSync(path)) {
      return null;
    }

    const record = pmSessionRecordSchema.safeParse(this.parseJson(readFileSync(path, "utf8")));
    if (!record.success) {
      this.logger.warn({ message: "PM's saved session can't be read, so PM starts a new one", path });
      return null;
    }

    return record.data.sessionId;
  }

  writePmSessionId(sessionId: string) {
    mkdirSync(this.directory, { recursive: true });
    writeFileSync(join(this.directory, PM_SESSION_FILE), `${JSON.stringify({ sessionId })}\n`);
  }

  readAgentSessionId(agentId: string) {
    return this.readAgentSessions()[agentId] ?? null;
  }

  writeAgentSessionId(agentId: string, sessionId: string) {
    mkdirSync(this.directory, { recursive: true });
    const sessions = { ...this.readAgentSessions(), [agentId]: sessionId };
    writeFileSync(join(this.directory, AGENT_SESSIONS_FILE), `${JSON.stringify(sessions)}\n`);
  }

  private readAgentSessions() {
    const path = join(this.directory, AGENT_SESSIONS_FILE);
    if (!existsSync(path)) {
      return {};
    }

    const record = agentSessionsRecordSchema.safeParse(this.parseJson(readFileSync(path, "utf8")));
    if (!record.success) {
      this.logger.warn({ message: "the agents' saved sessions can't be read, so they start new ones", path });
      return {};
    }

    return record.data;
  }

  private parseChatLine(line: string) {
    const record = chatRecordSchema.safeParse(this.parseJson(line));
    if (!record.success) {
      this.logger.warn({ message: "a chat history line can't be read, so it is left out", line });
      return [];
    }

    return [record.data];
  }

  private parseJson(text: string): unknown {
    try {
      return JSON.parse(text);
    } catch (error) {
      this.logger.warn({ message: "the office history holds text that is not JSON", error });
      return null;
    }
  }
}
