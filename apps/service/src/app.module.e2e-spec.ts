import { createHash } from "node:crypto";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { NestExpressApplication } from "@nestjs/platform-express";
import { Test } from "@nestjs/testing";
import request from "supertest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ADMIN_OFFICE_ACCESS_PATH } from "./access/const";
import { AppModule } from "./app.module";
import { configureOfficeApp } from "./configure-office-app";
import { OFFICE_HISTORY_DIRECTORY } from "./history/const";
import { START_AGENT_SESSION } from "./session/const";
import { FakeAgentSession } from "./session/testing/fake-agent-session";
import { answerAsAdminPanel } from "./testing/answer-as-admin-panel";

const API = "/api/office/v1";

describe("the office service", () => {
  let app: NestExpressApplication;
  let fake: FakeAgentSession;
  const authorization = "Bearer founder-token";
  const adminPanel = vi.fn(answerAsAdminPanel);

  beforeEach(async () => {
    adminPanel.mockClear();
    vi.stubGlobal("fetch", adminPanel);
    fake = new FakeAgentSession();
    const moduleRef = await Test.createTestingModule({ imports: [AppModule] })
      .overrideProvider(START_AGENT_SESSION)
      .useValue(fake.start)
      .overrideProvider(OFFICE_HISTORY_DIRECTORY)
      .useValue(mkdtempSync(join(tmpdir(), "office-history-")))
      .compile();

    app = moduleRef.createNestApplication<NestExpressApplication>();
    configureOfficeApp(app);
    await app.init();
  });

  afterEach(async () => {
    await app.close();
    vi.unstubAllGlobals();
  });

  it("refuses a request without an admin sign-in, without asking the admin panel", async () => {
    await request(app.getHttpServer()).get(`${API}/floor-plan`).expect(401);
    expect(adminPanel).not.toHaveBeenCalled();
  });

  it("asks the admin panel about the admin's own access token", async () => {
    await request(app.getHttpServer()).get(`${API}/floor-plan`).set("Authorization", authorization).expect(200);

    const [url, init] = adminPanel.mock.calls[0] ?? [];
    expect(String(url)).toBe(`http://localhost:3502${ADMIN_OFFICE_ACCESS_PATH}`);
    expect(new Headers(init?.headers).get("authorization")).toBe(authorization);
  });

  it("refuses an access token the admin panel does not accept", async () => {
    await request(app.getHttpServer())
      .get(`${API}/floor-plan`)
      .set("Authorization", "Bearer expired-token")
      .expect(401);
  });

  it("refuses an admin whose roles do not include office.use", async () => {
    await request(app.getHttpServer())
      .get(`${API}/floor-plan`)
      .set("Authorization", "Bearer support-token")
      .expect(403);
  });

  it("answers 503, not a sign-out, when the admin panel cannot be reached", async () => {
    await request(app.getHttpServer())
      .get(`${API}/floor-plan`)
      .set("Authorization", "Bearer unreachable-token")
      .expect(503);
  });

  it("refuses a request for a host that is not loopback, even with a sign-in", async () => {
    await request(app.getHttpServer())
      .get(`${API}/floor-plan`)
      .set("Host", "attacker.example:3506")
      .set("Authorization", authorization)
      .expect(403);
  });

  it("returns the floor plan built from the session's agents", async () => {
    const response = await request(app.getHttpServer())
      .get(`${API}/floor-plan`)
      .set("Authorization", authorization)
      .expect(200);

    expect(response.body.rooms).toContainEqual({ id: "management", kind: "department" });
    expect(response.body.rooms).not.toContainEqual({ id: "ba", kind: "department" });
    expect(response.body.occupants).toContainEqual({
      id: "ba-assistant",
      kind: "agent",
      roomId: "management",
      department: "ba",
      person: expect.objectContaining({ name: "Nigar", gender: "female" })
    });
    expect(response.body.occupants).toContainEqual({
      id: "Explore",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    });
  });

  it("hands a message to PM", async () => {
    await request(app.getHttpServer())
      .post(`${API}/messages`)
      .set("Authorization", authorization)
      .send({ text: "Hello PM" })
      .expect(202);

    await expect.poll(() => fake.prompts.map(({ message }) => message.content)).toEqual(["Hello PM"]);
  });

  it("takes an image too large for the default body limit, and serves it back by its hash", async () => {
    const bytes = Buffer.alloc(300_000, 7);
    const imageId = `${createHash("sha256").update(bytes).digest("hex")}.png`;

    await request(app.getHttpServer())
      .post(`${API}/messages`)
      .set("Authorization", authorization)
      .send({ text: "", images: [{ mediaType: "image/png", data: bytes.toString("base64") }] })
      .expect(202);
    const image = await request(app.getHttpServer())
      .get(`${API}/images/${imageId}`)
      .set("Authorization", authorization)
      .expect(200);

    expect(image.headers["content-type"]).toBe("image/png");
    expect(Buffer.compare(image.body, bytes)).toBe(0);
  });

  it("refuses an image id that is not a hash, and answers 404 for one it does not have", async () => {
    await request(app.getHttpServer())
      .get(`${API}/images/..%2Fchat.jsonl`)
      .set("Authorization", authorization)
      .expect(400);
    await request(app.getHttpServer())
      .get(`${API}/images/${"0".repeat(64)}.png`)
      .set("Authorization", authorization)
      .expect(404);
  });

  it("hands a message in an agent's conversation to that agent's own session, and says where it went", async () => {
    const response = await request(app.getHttpServer())
      .post(`${API}/messages`)
      .set("Authorization", authorization)
      .send({ text: "Check the brief", conversationId: "ba-assistant" })
      .expect(202);

    expect(response.body).toEqual({ conversationId: "ba-assistant" });
    expect(fake.options?.agent).toBe("ba-assistant");
  });

  it("refuses a message to a Claude Code session's conversation, which is only shown here", async () => {
    await request(app.getHttpServer())
      .post(`${API}/messages`)
      .set("Authorization", authorization)
      .send({ text: "Hello", conversationId: "session-464ad7ab" })
      .expect(400);
  });

  it("reads the plan's 5-hour and weekly limits", async () => {
    const response = await request(app.getHttpServer())
      .get(`${API}/limits`)
      .set("Authorization", authorization)
      .expect(200);

    expect(response.body).toEqual({
      available: true,
      fiveHour: { utilization: 34, resetsAt: "2026-11-24T18:20:00Z" },
      weekly: { utilization: 12, resetsAt: "2026-11-30T09:00:00Z" }
    });
  });

  it("rejects an empty message", async () => {
    await request(app.getHttpServer())
      .post(`${API}/messages`)
      .set("Authorization", authorization)
      .send({ text: "   " })
      .expect(400);
  });

  describe("activity from Claude Code's hooks", () => {
    const sessionId = "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e";
    const occupantIds = async () => {
      const response = await request(app.getHttpServer())
        .get(`${API}/floor-plan`)
        .set("Authorization", authorization)
        .expect(200);

      return response.body.occupants.map(({ id }: { id: string }) => id);
    };

    it("takes a hook's report without an admin sign-in and seats the session and its subagent", async () => {
      await request(app.getHttpServer())
        .post(`${API}/activity`)
        .send({ hook_event_name: "UserPromptSubmit", session_id: sessionId, prompt: "Look around" })
        .expect(202);
      await request(app.getHttpServer())
        .post(`${API}/activity`)
        .send({
          hook_event_name: "PreToolUse",
          session_id: sessionId,
          tool_name: "Agent",
          tool_use_id: "toolu_1",
          tool_input: { subagent_type: "superpowers:code-reviewer", prompt: "Review the diff" }
        })
        .expect(202);

      expect(adminPanel).not.toHaveBeenCalled();
      expect(await occupantIds()).toEqual(expect.arrayContaining(["session-464ad7ab", "superpowers:code-reviewer"]));
    });

    it("refuses a report a web page sends, with an Origin", async () => {
      await request(app.getHttpServer())
        .post(`${API}/activity`)
        .set("Origin", "https://attacker.example")
        .send({ hook_event_name: "Stop", session_id: sessionId })
        .expect(403);
    });

    it("refuses a report that is not JSON, as a cross-site form would send", async () => {
      await request(app.getHttpServer())
        .post(`${API}/activity`)
        .set("Content-Type", "text/plain")
        .send(JSON.stringify({ hook_event_name: "Stop", session_id: sessionId }))
        .expect(415);
    });

    it("refuses a report for a host that is not loopback", async () => {
      await request(app.getHttpServer())
        .post(`${API}/activity`)
        .set("Host", "attacker.example:3506")
        .send({ hook_event_name: "Stop", session_id: sessionId })
        .expect(403);
    });

    it("rejects a report the office cannot read", async () => {
      await request(app.getHttpServer())
        .post(`${API}/activity`)
        .send({ hook_event_name: "PreToolUse", session_id: sessionId })
        .expect(400);
    });

    it("still asks for a sign-in on every other route", async () => {
      await request(app.getHttpServer()).post(`${API}/messages`).send({ text: "Hello PM" }).expect(401);
      await request(app.getHttpServer()).get(`${API}/activity`).expect(401);
    });
  });
});
