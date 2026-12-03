import { createHash } from "node:crypto";
import { mkdtempSync } from "node:fs";
import type { ClientRequest, Server } from "node:http";
import { get as httpGet } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { FloorPlan } from "@agent-office/api";
import type { NestExpressApplication } from "@nestjs/platform-express";
import { Test } from "@nestjs/testing";
import { filter, firstValueFrom } from "rxjs";
import request from "supertest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { AppModule } from "./app.module";
import { configureOfficeApp } from "./configure-office-app";
import { OfficeEventBus } from "./events/office-event-bus.service";
import { OFFICE_HISTORY_DIRECTORY } from "./history/const";
import { START_AGENT_SESSION } from "./session/const";
import { FakeAgentSession } from "./session/testing/fake-agent-session";
import { answerAsGithub } from "./testing/answer-as-github";
import { TEST_WORKSPACE_ROOT } from "./testing/const";
import { OFFICE_DATA_DIRECTORY, WORKSPACE_ROOT } from "./workspace/const";

const API = "/api/office/v1";

describe("the office service", () => {
  let app: NestExpressApplication;
  let fake: FakeAgentSession;
  const github = vi.fn(answerAsGithub);
  let authorization: string;
  let firstSignIn: { superadmin: boolean };

  const signIn = (route: string, body: object) => request(app.getHttpServer()).post(`${API}/auth/${route}`).send(body);

  const startGithubSignIn = async () => {
    const response = await signIn("github/sign-ins", {}).expect(201);
    return response.body as { url: string; state: string };
  };

  beforeEach(async () => {
    github.mockClear();
    vi.stubGlobal("fetch", github);
    fake = new FakeAgentSession();
    const moduleRef = await Test.createTestingModule({ imports: [AppModule] })
      .overrideProvider(START_AGENT_SESSION)
      .useValue(fake.start)
      .overrideProvider(OFFICE_HISTORY_DIRECTORY)
      .useValue(mkdtempSync(join(tmpdir(), "office-history-")))
      .overrideProvider(WORKSPACE_ROOT)
      .useValue(TEST_WORKSPACE_ROOT)
      .overrideProvider(OFFICE_DATA_DIRECTORY)
      .useValue(mkdtempSync(join(tmpdir(), "office-data-")))
      .compile();

    app = moduleRef.createNestApplication<NestExpressApplication>();
    configureOfficeApp(app);
    await app.init();

    const { state } = await startGithubSignIn();
    const memberSignIn = await signIn("github/token", { code: "member-code", state }).expect(200);
    authorization = `Bearer ${memberSignIn.body.accessToken}`;
    firstSignIn = memberSignIn.body;
    github.mockClear();
  });

  afterEach(async () => {
    await app.close();
    vi.unstubAllGlobals();
  });

  it("refuses a request without a sign-in", async () => {
    await request(app.getHttpServer()).get(`${API}/floor-plan`).expect(401);
  });

  it("refuses an access token it never issued", async () => {
    await request(app.getHttpServer()).get(`${API}/floor-plan`).set("Authorization", "Bearer forged-token").expect(401);
  });

  describe("signing in", () => {
    it("makes the first member to sign in the superadmin, and nobody after them", async () => {
      expect(firstSignIn.superadmin).toBe(true);

      const { state } = await startGithubSignIn();
      const second = await signIn("github/token", { code: "second-member-code", state }).expect(200);
      expect(second.body.superadmin).toBe(false);

      const again = await startGithubSignIn();
      const first = await signIn("github/token", { code: "member-code", state: again.state }).expect(200);
      expect(first.body.superadmin).toBe(true);
    });

    it("has no password sign-in", async () => {
      await signIn("token", { email: "root@example.test", password: "a-password" }).expect(404);
    });

    it("sends GitHub a PKCE challenge and comes back to the office's own page", async () => {
      const { url, state } = await startGithubSignIn();

      const authorizeUrl = new URL(url);
      expect(authorizeUrl.origin + authorizeUrl.pathname).toBe("https://github.com/login/oauth/authorize");
      expect(authorizeUrl.searchParams.get("redirect_uri")).toBe("http://localhost:3500/ooauth2/callback/github");
      expect(authorizeUrl.searchParams.get("state")).toBe(state);
      expect(authorizeUrl.searchParams.get("code_challenge_method")).toBe("S256");
    });

    it("lets a member of the workspace's organization in, with a state that works once", async () => {
      const { state } = await startGithubSignIn();

      const response = await signIn("github/token", { code: "member-code", state }).expect(200);
      await request(app.getHttpServer())
        .get(`${API}/floor-plan`)
        .set("Authorization", `Bearer ${response.body.accessToken}`)
        .expect(200);

      const [, exchange] = github.mock.calls[0] ?? [];
      expect(JSON.parse(String(exchange?.body))).toMatchObject({
        code: "member-code",
        code_verifier: expect.any(String)
      });
      expect(String(github.mock.calls[1]?.[0])).toBe("https://api.github.com/user/memberships/orgs/example-org");
      await signIn("github/token", { code: "member-code", state }).expect(401);
    });

    it("refuses a GitHub account outside the organization", async () => {
      const { state } = await startGithubSignIn();

      await signIn("github/token", { code: "outsider-code", state }).expect(403);
    });

    it("refuses a state it never handed out, without asking GitHub", async () => {
      await signIn("github/token", { code: "member-code", state: "made-up-state" }).expect(401);
      expect(github).not.toHaveBeenCalled();
    });

    it("refuses a code GitHub doesn't accept", async () => {
      const { state } = await startGithubSignIn();

      await signIn("github/token", { code: "used-code", state }).expect(401);
    });

    it("answers 502 when GitHub can't be reached", async () => {
      const { state } = await startGithubSignIn();

      await signIn("github/token", { code: "unreachable-code", state }).expect(502);
    });

    it("refuses signing in for a host that is not loopback", async () => {
      await signIn("github/sign-ins", {}).set("Host", "attacker.example:3500").expect(403);
    });
  });

  it("refuses a request for a host that is not loopback, even with a sign-in", async () => {
    await request(app.getHttpServer())
      .get(`${API}/floor-plan`)
      .set("Host", "attacker.example:3500")
      .set("Authorization", authorization)
      .expect(403);
  });

  it("returns the floor plan built from the workspace's rooms and agent files", async () => {
    const response = await request(app.getHttpServer())
      .get(`${API}/floor-plan`)
      .set("Authorization", authorization)
      .expect(200);

    expect(response.body.rooms).toContainEqual({ id: "management", kind: "department" });
    expect(response.body.rooms).toContainEqual({ id: "lab", kind: "department" });
    expect(response.body.rooms).not.toContainEqual({ id: "ba", kind: "department" });
    expect(response.body.occupants).toContainEqual({
      id: "ba-assistant",
      kind: "agent",
      roomId: "management",
      department: "ba",
      person: expect.objectContaining({ name: "Nigar", gender: "female" })
    });
    expect(response.body.occupants).toContainEqual({
      id: "pm-coordinator",
      kind: "agent",
      roomId: "management",
      department: "pm",
      person: expect.objectContaining({ name: "Aysel" })
    });
    expect((response.body as FloorPlan).occupants.map(({ id }) => id)).not.toContain("Explore");
  });

  describe("founders' desks", () => {
    const readFloorPlan = async () => {
      const response = await request(app.getHttpServer())
        .get(`${API}/floor-plan`)
        .set("Authorization", authorization)
        .expect(200);
      return response.body as FloorPlan;
    };

    const openEventStream = async (founderAuthorization: string) => {
      const server: Server = app.getHttpServer();
      if (!server.listening) {
        await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
      }
      const { port } = server.address() as AddressInfo;

      return new Promise<ClientRequest>((resolve, reject) => {
        const stream = httpGet(
          { host: "127.0.0.1", port, path: `${API}/events`, headers: { authorization: founderAuthorization } },
          response => response.once("data", () => resolve(stream))
        );
        stream.on("error", reject);
      });
    };

    it("starts with an empty founders' room, and seats each member at a desk of their own as they enter", async () => {
      const empty = await readFloorPlan();
      expect(empty.occupants.filter(({ roomId }) => roomId === "founders")).toEqual([]);

      const { state } = await startGithubSignIn();
      const second = await signIn("github/token", { code: "second-member-code", state }).expect(200);
      const firstPage = await openEventStream(authorization);
      const secondPage = await openEventStream(`Bearer ${second.body.accessToken}`);
      const floorPlan = await readFloorPlan();
      firstPage.destroy();
      secondPage.destroy();

      expect(floorPlan.occupants.filter(({ roomId }) => roomId === "founders")).toEqual([
        { id: "founder-octocat", kind: "person", roomId: "founders", department: null, person: null },
        { id: "founder-hubot", kind: "person", roomId: "founders", department: null, person: null }
      ]);
      expect(floorPlan.present).toEqual(["founder-octocat", "founder-hubot"]);
      expect(String(github.mock.calls[2]?.[0])).toBe("https://api.github.com/user");
    });

    it("says a founder's message from their own desk", async () => {
      const said = firstValueFrom(
        app
          .get(OfficeEventBus)
          .stream()
          .pipe(filter(event => event.type === "chat.message"))
      );

      await request(app.getHttpServer())
        .post(`${API}/messages`)
        .set("Authorization", authorization)
        .send({ text: "Hello PM" })
        .expect(202);

      expect(await said).toMatchObject({ actorId: "founder-octocat", text: "Hello PM" });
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

    it("takes a hook's report without a sign-in and seats the session and its subagent", async () => {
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
        .set("Host", "attacker.example:3500")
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
