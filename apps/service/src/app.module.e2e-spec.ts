import type { NestExpressApplication } from "@nestjs/platform-express";
import { Test } from "@nestjs/testing";
import request from "supertest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ADMIN_OFFICE_ACCESS_PATH } from "./access/const";
import { AppModule } from "./app.module";
import { START_AGENT_SESSION } from "./session/const";
import { FakeAgentSession } from "./session/testing/fake-agent-session";
import { answerAsAdminPanel } from "./testing/answer-as-admin-panel";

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
      .compile();

    app = moduleRef.createNestApplication<NestExpressApplication>();
    await app.init();
  });

  afterEach(async () => {
    await app.close();
    vi.unstubAllGlobals();
  });

  it("refuses a request without an admin sign-in, without asking the admin panel", async () => {
    await request(app.getHttpServer()).get("/floor-plan").expect(401);
    expect(adminPanel).not.toHaveBeenCalled();
  });

  it("asks the admin panel about the admin's own access token", async () => {
    await request(app.getHttpServer()).get("/floor-plan").set("Authorization", authorization).expect(200);

    const [url, init] = adminPanel.mock.calls[0] ?? [];
    expect(String(url)).toBe(`http://localhost:3502${ADMIN_OFFICE_ACCESS_PATH}`);
    expect(new Headers(init?.headers).get("authorization")).toBe(authorization);
  });

  it("refuses an access token the admin panel does not accept", async () => {
    await request(app.getHttpServer()).get("/floor-plan").set("Authorization", "Bearer expired-token").expect(401);
  });

  it("refuses an admin whose roles do not include office.use", async () => {
    await request(app.getHttpServer()).get("/floor-plan").set("Authorization", "Bearer support-token").expect(403);
  });

  it("answers 503, not a sign-out, when the admin panel cannot be reached", async () => {
    await request(app.getHttpServer()).get("/floor-plan").set("Authorization", "Bearer unreachable-token").expect(503);
  });

  it("refuses a request for a host that is not loopback, even with a sign-in", async () => {
    await request(app.getHttpServer())
      .get("/floor-plan")
      .set("Host", "attacker.example:3506")
      .set("Authorization", authorization)
      .expect(403);
  });

  it("returns the floor plan built from the session's agents", async () => {
    const response = await request(app.getHttpServer())
      .get("/floor-plan")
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
      .post("/messages")
      .set("Authorization", authorization)
      .send({ text: "Hello PM" })
      .expect(202);

    await expect.poll(() => fake.prompts.map(({ message }) => message.content)).toEqual(["Hello PM"]);
  });

  it("rejects an empty message", async () => {
    await request(app.getHttpServer())
      .post("/messages")
      .set("Authorization", authorization)
      .send({ text: "   " })
      .expect(400);
  });
});
