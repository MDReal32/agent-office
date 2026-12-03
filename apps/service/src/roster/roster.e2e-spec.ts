import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { type FloorPlan, OFFICE_EVENT, type OfficeEvent, type Person, type RosterAgent } from "@agent-office/api";
import type { NestExpressApplication } from "@nestjs/platform-express";
import { Test } from "@nestjs/testing";
import request from "supertest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { AppModule } from "../app.module";
import { configureOfficeApp } from "../configure-office-app";
import { OfficeEventBus } from "../events/office-event-bus.service";
import { RUN_PROGRAM } from "../hiring/const";
import { FAKE_PULL_REQUEST_URL, fakePrograms } from "../hiring/testing/fake-programs";
import type { ProgramCall } from "../hiring/testing/program-call";
import { OFFICE_HISTORY_DIRECTORY } from "../history/const";
import { START_AGENT_SESSION } from "../session/const";
import { FakeAgentSession } from "../session/testing/fake-agent-session";
import { answerAsGithub } from "../testing/answer-as-github";
import { STARTING_AGENTS_DIRECTORY, TEST_WORKSPACE_ROOT } from "../testing/const";
import { OFFICE_CONFIG_FILE, OFFICE_DATA_DIRECTORY, WORKSPACE_ROOT } from "../workspace/const";
import { RUN_DRAFT_QUERY } from "./const";
import { answerDraftAsClaude } from "./testing/answer-draft-as-claude";
import type { DraftQueryParams } from "./types/draft-query-params";

const API = "/api/office/v1";

const LEYLA: Person = {
  name: "Leyla",
  gender: "female",
  look: {
    skin: "#f1c7a5",
    hair: "bun",
    hairColor: "#1c1917",
    top: "#0d9488",
    bottom: "#1e293b",
    glasses: true,
    beard: false
  }
};

const RESEARCHER: RosterAgent = {
  id: "researcher",
  description: "Reads papers and sums them up.",
  department: "research",
  model: "sonnet",
  tools: ["Read", "Grep", "WebSearch"],
  person: LEYLA,
  instructions: "You are the office's researcher."
};

describe("editing the office's rooms and agents", () => {
  let app: NestExpressApplication;
  let workspace: string;
  let published: OfficeEvent[];
  let superadmin: string;
  let member: string;
  let draftAnswer: unknown;
  let askedForDrafts: DraftQueryParams[];
  let programCalls: ProgramCall[];

  const api = () => request(app.getHttpServer());

  const signInAs = async (code: string) => {
    const started = await api().post(`${API}/auth/github/sign-ins`).send({}).expect(201);
    const signedIn = await api().post(`${API}/auth/github/token`).send({ code, state: started.body.state }).expect(200);
    return `Bearer ${signedIn.body.accessToken}`;
  };

  const readFloorPlan = async () => {
    const response = await api().get(`${API}/floor-plan`).set("Authorization", superadmin).expect(200);
    return response.body as FloorPlan;
  };

  const readWorkspaceFile = (path: string) => readFileSync(join(workspace, path), "utf8");

  beforeEach(async () => {
    vi.stubGlobal("fetch", vi.fn(answerAsGithub));
    draftAnswer = { reply: "Drafted Leyla.", roomId: "lab", agent: RESEARCHER };
    askedForDrafts = [];
    programCalls = [];
    workspace = mkdtempSync(join(tmpdir(), "office-workspace-"));
    cpSync(TEST_WORKSPACE_ROOT, workspace, { recursive: true });
    writeFileSync(
      join(workspace, OFFICE_CONFIG_FILE),
      `# The test workspace's office.\n${readWorkspaceFile(OFFICE_CONFIG_FILE)}`
    );

    const moduleRef = await Test.createTestingModule({ imports: [AppModule] })
      .overrideProvider(START_AGENT_SESSION)
      .useValue(new FakeAgentSession().start)
      .overrideProvider(OFFICE_HISTORY_DIRECTORY)
      .useValue(mkdtempSync(join(tmpdir(), "office-history-")))
      .overrideProvider(WORKSPACE_ROOT)
      .useValue(workspace)
      .overrideProvider(RUN_DRAFT_QUERY)
      .useValue(answerDraftAsClaude(() => draftAnswer, askedForDrafts))
      .overrideProvider(OFFICE_DATA_DIRECTORY)
      .useValue(mkdtempSync(join(tmpdir(), "office-data-")))
      .overrideProvider(RUN_PROGRAM)
      .useValue(fakePrograms(workspace, programCalls))
      .compile();

    app = moduleRef.createNestApplication<NestExpressApplication>();
    configureOfficeApp(app);
    await app.init();

    published = [];
    app
      .get(OfficeEventBus)
      .stream()
      .subscribe(event => published.push(event));
    superadmin = await signInAs("member-code");
    member = await signInAs("second-member-code");
  });

  afterEach(async () => {
    await app.close();
    vi.unstubAllGlobals();
  });

  it("shows the superadmin the workspace's rooms, agents and coordinator", async () => {
    const response = await api().get(`${API}/roster`).set("Authorization", superadmin).expect(200);

    expect(response.body).toEqual({
      rooms: [
        { id: "management", departments: ["pm", "ba"] },
        { id: "lab", departments: [] }
      ],
      agents: [
        {
          id: "ba-assistant",
          description: "",
          department: "ba",
          model: null,
          tools: [],
          person: expect.objectContaining({ name: "Nigar" }),
          instructions: "The test workspace's business analyst.\n"
        }
      ],
      coordinator: "pm-coordinator"
    });
  });

  it("refuses anyone but the superadmin", async () => {
    await api().get(`${API}/roster`).set("Authorization", member).expect(403);
    await api().post(`${API}/roster/agents`).set("Authorization", member).send(RESEARCHER).expect(403);
    await api().delete(`${API}/roster/rooms/lab`).set("Authorization", member).expect(403);
  });

  it("adds an agent's file and seats it at once, on every open page", async () => {
    await api()
      .put(`${API}/roster/rooms/lab`)
      .set("Authorization", superadmin)
      .send({ id: "lab", departments: ["research"] })
      .expect(200);
    await api().post(`${API}/roster/agents`).set("Authorization", superadmin).send(RESEARCHER).expect(201);

    expect(readWorkspaceFile(".claude/agents/researcher.md")).toBe(
      [
        "---",
        "name: researcher",
        "description: Reads papers and sums them up.",
        "department: research",
        "model: sonnet",
        "tools: Read, Grep, WebSearch",
        "person:",
        "  name: Leyla",
        "  gender: female",
        "  look:",
        '    skin: "#f1c7a5"',
        "    hair: bun",
        '    hairColor: "#1c1917"',
        '    top: "#0d9488"',
        '    bottom: "#1e293b"',
        "    glasses: true",
        "    beard: false",
        "---",
        "",
        "You are the office's researcher.",
        ""
      ].join("\n")
    );
    expect((await readFloorPlan()).occupants).toContainEqual({
      id: "researcher",
      kind: "agent",
      roomId: "lab",
      department: "research",
      person: RESEARCHER.person
    });
    expect(published.at(-1)).toEqual({ type: OFFICE_EVENT.floorPlanChanged, floorPlan: await readFloorPlan() });
  });

  it("changes an agent, keeping the settings the page doesn't edit", async () => {
    const agentFile = ".claude/agents/ba-assistant.md";
    writeFileSync(
      join(workspace, agentFile),
      readWorkspaceFile(agentFile).replace("---\n", "---\ndisallowedTools: mcp__*\n")
    );
    const { id: _id, ...changes } = { ...RESEARCHER, department: "pm", person: null, tools: [] };

    const response = await api()
      .put(`${API}/roster/agents/ba-assistant`)
      .set("Authorization", superadmin)
      .send(changes)
      .expect(200);

    expect(response.body).toEqual({ ...changes, id: "ba-assistant" });
    expect(readWorkspaceFile(agentFile)).toContain("disallowedTools: mcp__*");
    expect(readWorkspaceFile(agentFile)).not.toContain("person:");
    expect(readWorkspaceFile(agentFile)).not.toContain("tools: ");
    expect((await readFloorPlan()).occupants).toContainEqual(
      expect.objectContaining({ id: "ba-assistant", roomId: "management", department: "pm", person: null })
    );
  });

  it("removes an agent's file and its desk", async () => {
    await api().delete(`${API}/roster/agents/ba-assistant`).set("Authorization", superadmin).expect(204);

    expect(existsSync(join(workspace, ".claude/agents/ba-assistant.md"))).toBe(false);
    expect((await readFloorPlan()).occupants.map(({ id }) => id)).not.toContain("ba-assistant");
    await api().delete(`${API}/roster/agents/ba-assistant`).set("Authorization", superadmin).expect(404);
  });

  it("keeps HR, which is built in: it can be changed but not removed", async () => {
    cpSync(join(STARTING_AGENTS_DIRECTORY, "hr.md"), join(workspace, ".claude/agents/hr.md"));

    await api().delete(`${API}/roster/agents/hr`).set("Authorization", superadmin).expect(409);
    expect(existsSync(join(workspace, ".claude/agents/hr.md"))).toBe(true);
  });

  it("refuses an agent that exists, takes the coordinator's name or an office desk's", async () => {
    const create = (agent: RosterAgent) =>
      api().post(`${API}/roster/agents`).set("Authorization", superadmin).send(agent);

    await create({ ...RESEARCHER, id: "ba-assistant" }).expect(409);
    await create({ ...RESEARCHER, id: "pm-coordinator" }).expect(409);
    await create({ ...RESEARCHER, id: "session-1234" }).expect(409);
    await create({ ...RESEARCHER, id: "Not An Id" }).expect(400);
    await create({ ...RESEARCHER, id: "bearded", person: { ...LEYLA, look: { ...LEYLA.look, beard: true } } }).expect(
      400
    );
  });

  it("adds, renames and removes rooms, keeping the rest of office.yml as it was", async () => {
    const rooms = `${API}/roster/rooms`;
    await api()
      .post(rooms)
      .set("Authorization", superadmin)
      .send({ id: "studio", departments: ["design"] })
      .expect(201);
    await api()
      .put(`${rooms}/management`)
      .set("Authorization", superadmin)
      .send({ id: "office", departments: ["pm"] })
      .expect(200);
    await api().delete(`${rooms}/lab`).set("Authorization", superadmin).expect(204);

    const config = readWorkspaceFile(OFFICE_CONFIG_FILE);
    expect(config).toContain("# The test workspace's office.");
    expect(config).toContain("rooms:\n  office: [pm]\n  studio: [design]\n");
    expect(config).toContain("github-org: example-org");
    expect((await readFloorPlan()).rooms.map(({ id }) => id)).toEqual(["office", "studio", "founders", "lobby"]);
    expect((await readFloorPlan()).occupants).toContainEqual(
      expect.objectContaining({ id: "ba-assistant", roomId: "lobby", department: "ba" })
    );
  });

  it("refuses a room that exists, an office room's name, or a department another room holds", async () => {
    const rooms = `${API}/roster/rooms`;

    await api().post(rooms).set("Authorization", superadmin).send({ id: "lab", departments: [] }).expect(409);
    await api().post(rooms).set("Authorization", superadmin).send({ id: "lobby", departments: [] }).expect(409);
    await api()
      .post(rooms)
      .set("Authorization", superadmin)
      .send({ id: "studio", departments: ["ba"] })
      .expect(409);
    await api()
      .put(`${rooms}/attic`)
      .set("Authorization", superadmin)
      .send({ id: "attic", departments: [] })
      .expect(404);
    await api()
      .post(rooms)
      .set("Authorization", superadmin)
      .send({ id: "studio", departments: ["x", "x"] })
      .expect(400);
  });

  describe("shaping an agent with Claude", () => {
    const ask = (text: string) => [{ author: "founder", text }];
    const draft = (body: object, token = superadmin) =>
      api().post(`${API}/roster/agent-drafts`).set("Authorization", token).send(body);

    it("answers with Claude's agent, its room and reply, and saves nothing", async () => {
      const response = await draft({ messages: ask("I want a researcher."), current: null, editing: null }).expect(200);

      expect(response.body).toEqual({ reply: "Drafted Leyla.", roomId: "lab", agent: RESEARCHER });
      expect(existsSync(join(workspace, ".claude/agents/researcher.md"))).toBe(false);
      expect(askedForDrafts[0]?.prompt).toContain("- management: pm, ba\n- lab: no departments yet");
      expect(askedForDrafts[0]?.prompt).toContain("Founder: I want a researcher.");
      expect(askedForDrafts[0]?.prompt).toContain("- ba-assistant (Nigar, ba)");
      expect(askedForDrafts[0]?.options).toMatchObject({ tools: [], settingSources: [], persistSession: false });
    });

    it("keeps a department in the room that holds it, and a saved agent's id", async () => {
      draftAnswer = { reply: "Done.", roomId: "lab", agent: { ...RESEARCHER, id: "renamed", department: "ba" } };

      const response = await draft({
        messages: ask("Make it read only."),
        current: { roomId: "management", agent: { ...RESEARCHER, id: "ba-assistant", description: "" } },
        editing: "ba-assistant"
      }).expect(200);

      expect(response.body.roomId).toBe("management");
      expect(response.body.agent.id).toBe("ba-assistant");
      expect(askedForDrafts[0]?.prompt).toContain("changing the saved agent ba-assistant");
      expect(askedForDrafts[0]?.prompt).not.toContain("- ba-assistant (Nigar, ba)");
    });

    it("refuses an answer Claude got wrong, a saved agent that isn't there, and anyone but the superadmin", async () => {
      await draft({ messages: ask("Change it."), current: null, editing: "ghost" }).expect(404);
      await draft({ messages: ask(" "), current: null, editing: null }).expect(400);
      await draft({ messages: [{ author: "claude", text: "Hello." }], current: null, editing: null }).expect(400);
      await draft({ messages: ask("I want a researcher."), current: null, editing: null }, member).expect(403);

      draftAnswer = { reply: "Done.", roomId: "lab", agent: { ...RESEARCHER, tools: "Read" } };
      await draft({ messages: ask("I want a researcher."), current: null, editing: null }).expect(502);
    });
  });

  describe("hiring a new agent", () => {
    const HIRE_DESCRIPTION = {
      branch: "feat/agents/researcher",
      commitMessage: "feat(agents): add the researcher",
      title: "Add the researcher",
      body: "Adds Leyla, who reads papers.",
      announcement: "I'm hiring Leyla as the researcher."
    };
    const hire = (token = superadmin) =>
      api().post(`${API}/roster/hires`).set("Authorization", token).send({ roomId: "lab", agent: RESEARCHER });
    const worktreeOf = () => programCalls.find(({ args }) => args[1] === "add")?.args[4] ?? "";

    beforeEach(() => {
      draftAnswer = HIRE_DESCRIPTION;
      cpSync(join(STARTING_AGENTS_DIRECTORY, "hr.md"), join(workspace, ".claude/agents/hr.md"));
    });

    it("has HR write the pull request, opens it into the default branch, and leaves the checkout alone", async () => {
      const response = await hire().expect(201);

      expect(response.body).toEqual({ number: 7, url: FAKE_PULL_REQUEST_URL });
      expect(existsSync(join(workspace, ".claude/agents/researcher.md"))).toBe(false);
      expect(readFileSync(join(worktreeOf(), ".claude/agents/researcher.md"), "utf8")).toContain("name: researcher");
      expect(readFileSync(join(worktreeOf(), OFFICE_CONFIG_FILE), "utf8")).toContain("lab: [research]");
      expect(askedForDrafts[0]?.options).toMatchObject({
        settingSources: ["project"],
        systemPrompt: { append: expect.stringContaining("You are Nadia") }
      });
      expect(programCalls.map(({ program, args }) => [program, ...args.slice(0, 2)])).toEqual(
        expect.arrayContaining([
          ["git", "commit", "-m"],
          ["git", "push", "--set-upstream"],
          ["gh", "pr", "create"]
        ])
      );
      expect(programCalls.find(({ program }) => program === "gh")?.args).toEqual(
        expect.arrayContaining(["--base", "main", "--head", HIRE_DESCRIPTION.branch])
      );
    });

    it("seats the agent as being hired and has HR announce the pull request", async () => {
      await hire().expect(201);

      const researcher = (await readFloorPlan()).occupants.find(({ id }) => id === "researcher");
      expect(researcher).toMatchObject({ roomId: "lab", hiring: { number: 7, url: FAKE_PULL_REQUEST_URL } });
      expect(published).toContainEqual({
        type: OFFICE_EVENT.chatMessage,
        actorId: "hr",
        text: `${HIRE_DESCRIPTION.announcement}\n\n${FAKE_PULL_REQUEST_URL}`,
        conversationId: "hr"
      });
    });

    it("refuses hiring an agent twice, an agent the workspace has, and anyone but the superadmin", async () => {
      await hire(member).expect(403);
      await hire().expect(201);
      await hire().expect(409);
      await api()
        .post(`${API}/roster/hires`)
        .set("Authorization", superadmin)
        .send({ roomId: "management", agent: { ...RESEARCHER, id: "ba-assistant" } })
        .expect(409);
    });
  });
});
