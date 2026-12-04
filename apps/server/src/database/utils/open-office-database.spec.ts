import { mkdirSync, mkdtempSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { SuperadminService } from "../../auth/superadmin.service";
import { ChatImageStoreService } from "../../history/chat-image-store.service";
import { OfficeHistoryService } from "../../history/office-history.service";
import { DATABASE_FILE_NAME } from "../const";
import { openOfficeDatabase } from "./open-office-database";

const writeLegacyData = (directory: string) => {
  mkdirSync(join(directory, "history/images"), { recursive: true });
  writeFileSync(join(directory, "superadmin.json"), '{"login":"octocat"}\n');
  writeFileSync(
    join(directory, "history/chat.jsonl"),
    [
      '{"type":"chat.message","actorId":"founder-octocat","text":"Morning","conversationId":null}',
      '{"type":"chat.message","actorId":"pm-coordinator","text":"Hi","conversationId":null,"imageIds":["a.png"]}',
      '{"type":"chat.mess'
    ].join("\n")
  );
  writeFileSync(join(directory, "history/pm-session.json"), '{"sessionId":"pm-1"}\n');
  writeFileSync(join(directory, "history/agent-sessions.json"), '{"hr":"hr-1"}\n');
  writeFileSync(join(directory, "history/images", `${"0".repeat(64)}.png`), "a picture");
};

describe("openOfficeDatabase", () => {
  it("brings the old data folder into a new database once, and leaves out what it can't read", () => {
    const root = mkdtempSync(join(tmpdir(), "office-database-"));
    const legacy = join(root, "data");
    writeLegacyData(legacy);
    const file = join(root, DATABASE_FILE_NAME);

    const database = openOfficeDatabase(file, legacy);
    const history = new OfficeHistoryService(database);

    expect(new SuperadminService(database).find()).toBe("octocat");
    expect(history.readChat().map(({ text }) => text)).toEqual(["Morning", "Hi"]);
    expect(history.readChat()[1]?.imageIds).toEqual(["a.png"]);
    expect(history.readPmSessionId()).toBe("pm-1");
    expect(history.readAgentSessionId("hr")).toBe("hr-1");
    const [imageId] = database
      .prepare("SELECT id FROM chat_images")
      .all()
      .map(({ id }) => String(id));
    expect(new ChatImageStoreService(database).read(imageId ?? "").bytes.toString()).toBe("a picture");
    expect(statSync(file).mode & 0o777).toBe(0o600);
    database.close();

    writeFileSync(join(legacy, "history/pm-session.json"), '{"sessionId":"pm-2"}\n');
    const reopened = openOfficeDatabase(file, legacy);
    expect(new OfficeHistoryService(reopened).readPmSessionId()).toBe("pm-1");
    expect(new OfficeHistoryService(reopened).readChat()).toHaveLength(2);
    reopened.close();
  });

  it("starts empty when there is no old data folder", () => {
    const root = mkdtempSync(join(tmpdir(), "office-database-"));

    const database = openOfficeDatabase(join(root, DATABASE_FILE_NAME), join(root, "data"));

    expect(new SuperadminService(database).find()).toBeNull();
    database.close();
  });
});
