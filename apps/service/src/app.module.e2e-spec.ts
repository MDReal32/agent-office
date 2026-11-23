import type { NestExpressApplication } from "@nestjs/platform-express";
import { Test } from "@nestjs/testing";
import request from "supertest";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { AppModule } from "./app.module";
import { env } from "./env";
import { START_AGENT_SESSION } from "./session/const";
import { FakeAgentSession } from "./session/testing/fake-agent-session";

describe("the office service", () => {
  let app: NestExpressApplication;
  let fake: FakeAgentSession;
  const authorization = `Bearer ${env.OFFICE_API_TOKEN}`;

  beforeEach(async () => {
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
  });

  it("refuses a request without the office token", async () => {
    await request(app.getHttpServer()).get("/floor-plan").expect(401);
  });

  it("refuses a request with the wrong token", async () => {
    await request(app.getHttpServer()).get("/floor-plan").set("Authorization", "Bearer wrong-token").expect(401);
  });

  it("refuses a request for a host that is not loopback, even with the token", async () => {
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

    expect(response.body.rooms).toContainEqual({ id: "ba", kind: "department" });
    expect(response.body.occupants).toContainEqual({ id: "ba-assistant", kind: "agent", roomId: "ba" });
    expect(response.body.occupants).toContainEqual({ id: "Explore", kind: "agent", roomId: "lobby" });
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
