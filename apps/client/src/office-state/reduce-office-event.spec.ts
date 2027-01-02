import { FOUNDER_DESK_PREFIX, OFFICE_EVENT } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../testing/captured-floor-plan";
import { CAPTURED_OFFICE_EVENTS } from "../testing/captured-office-events";
import { createOfficeState } from "./create-office-state";
import { reduceOfficeEvent } from "./reduce-office-event";
import type { OfficeState } from "./types/office-state";

const replay = (count: number) =>
  CAPTURED_OFFICE_EVENTS.slice(0, count).reduce(reduceOfficeEvent, createOfficeState(CAPTURED_FLOOR_PLAN));

const indexAfter = (type: string) => CAPTURED_OFFICE_EVENTS.findIndex(event => event.type === type) + 1;

describe("reduceOfficeEvent", () => {
  it("tells whoever shows the company brief each time it changes", () => {
    const office = createOfficeState(CAPTURED_FLOOR_PLAN);
    const changed = reduceOfficeEvent(office, { type: OFFICE_EVENT.briefChanged });
    const changedAgain = reduceOfficeEvent(changed, { type: OFFICE_EVENT.briefChanged });

    expect(new Set([office.briefChange, changed.briefChange, changedAgain.briefChange]).size).toBe(3);
  });

  it("tells whoever asks about a repository each time it comes further", () => {
    const office = createOfficeState(CAPTURED_FLOOR_PLAN);
    const changed = reduceOfficeEvent(office, { type: OFFICE_EVENT.connectionChanged });

    expect(changed.connectionChange).not.toBe(office.connectionChange);
    expect(changed.briefChange).toBe(office.briefChange);
  });

  it("tells whoever asks whether a repository leaves each time it comes further", () => {
    const office = createOfficeState(CAPTURED_FLOOR_PLAN);
    const changed = reduceOfficeEvent(office, { type: OFFICE_EVENT.disconnectionChanged });

    expect(changed.disconnectionChange).not.toBe(office.disconnectionChange);
    expect(changed.connectionChange).toBe(office.connectionChange);
  });

  it("gives every occupant of the floor plan an idle desk", () => {
    const office = createOfficeState(CAPTURED_FLOOR_PLAN);

    expect([...office.desks.keys()]).toHaveLength(CAPTURED_FLOOR_PLAN.occupants.length);
    expect([...office.desks.values()].every(desk => desk.status === "idle")).toBe(true);
  });

  it("keeps a founder's desk empty until they are present, and empties it again when they leave", () => {
    const office = createOfficeState(CAPTURED_FLOOR_PLAN);
    expect(office.desks.get("founder-root")?.present).toBe(false);
    expect(office.desks.get("pm-coordinator")?.present).toBe(true);

    const present = reduceOfficeEvent(office, {
      type: OFFICE_EVENT.presenceChanged,
      actorId: "founder-root",
      present: true
    });
    expect(present.desks.get("founder-root")?.present).toBe(true);

    const away = reduceOfficeEvent(present, {
      type: OFFICE_EVENT.presenceChanged,
      actorId: "founder-root",
      present: false
    });
    expect(away.desks.get("founder-root")).toMatchObject({ present: false, occupant: { id: "founder-root" } });
  });

  it("moves the desks to a changed floor plan, keeping what each still-seated desk shows", () => {
    const working = replay(indexAfter(OFFICE_EVENT.workStarted) + 1);
    const occupants = CAPTURED_FLOOR_PLAN.occupants
      .filter(({ id }) => id !== "architect-gate")
      .map(occupant => (occupant.id === "general-purpose" ? { ...occupant, roomId: "lab" } : occupant));

    const office = reduceOfficeEvent(working, {
      type: OFFICE_EVENT.floorPlanChanged,
      floorPlan: {
        ...CAPTURED_FLOOR_PLAN,
        rooms: [{ id: "lab", kind: "department" }, ...CAPTURED_FLOOR_PLAN.rooms],
        occupants
      }
    });

    expect(office.rooms[0]).toEqual({ id: "lab", kind: "department" });
    expect(office.desks.get("architect-gate")).toBeUndefined();
    expect(office.desks.get("general-purpose")).toMatchObject({ status: "working", occupant: { roomId: "lab" } });
    expect(office.desks.get("founder-root")?.present).toBe(false);
    expect(office.chat).toEqual(working.chat);
  });

  it("keeps every agent the agents proposed in order, once each, for the editor to open", () => {
    const proposal = {
      id: "proposal-1",
      proposedBy: "hr",
      note: "Check its tools.",
      existing: null,
      draft: {
        roomId: "engineering",
        agent: {
          id: "e2e-tester",
          description: "Writes the end-to-end specs.",
          department: "qa",
          model: null,
          backupModel: null,
          effort: null,
          tools: [],
          person: null,
          instructions: ""
        }
      }
    };

    const later = { ...proposal, id: "proposal-2" };

    const office = [proposal, later, proposal].reduce<OfficeState>(
      (state, proposed) => reduceOfficeEvent(state, { type: OFFICE_EVENT.agentProposed, proposal: proposed }),
      createOfficeState(CAPTURED_FLOOR_PLAN)
    );

    expect(createOfficeState(CAPTURED_FLOOR_PLAN).agentProposals).toEqual([]);
    expect(office.agentProposals).toEqual([proposal, later]);
  });

  it("marks a turn in progress once the founder writes", () => {
    const office = replay(1);

    expect(office.chat).toEqual([{ id: 0, actorId: "founder-root", text: expect.any(String), conversationId: null }]);
    expect(office.turnInProgress).toBe(true);
  });

  it("shows the agent PM started at work, with its assignment and tool", () => {
    const office = replay(indexAfter(OFFICE_EVENT.workStarted) + 1);
    const desk = office.desks.get("general-purpose");

    expect(desk?.status).toBe("working");
    expect(desk?.assignment).toContain("smoke test");
    expect(desk?.tool).toBe("Glob");
    expect(desk?.usage?.toolUses).toBe(1);
  });

  it("keeps the refused tool at the desk of the agent that asked", () => {
    const office = replay(indexAfter(OFFICE_EVENT.permissionDenied));

    expect(office.desks.get("general-purpose")?.refusedTool).toBe("Write");
  });

  it("ends the run with the agent's report, PM idle and the session's cost", () => {
    const office = replay(CAPTURED_OFFICE_EVENTS.length);
    const agent = office.desks.get("general-purpose");

    expect(agent?.status).toBe("done");
    expect(agent?.tool).toBeNull();
    expect(agent?.summary).toContain("write: refused");
    expect(office.desks.get("pm-coordinator")?.status).toBe("idle");
    expect(office.chat.map(entry => entry.actorId)).toEqual([
      "founder-root",
      "pm-coordinator",
      "general-purpose",
      "pm-coordinator"
    ]);
    expect(office.turnInProgress).toBe(false);
    expect(office.costUsd).toBeCloseTo(0.65, 2);
  });

  it("keeps the coordinator working on a plan while they answer in the chat", () => {
    const { coordinator } = CAPTURED_FLOOR_PLAN;
    const plan = { actorId: coordinator, taskId: "work-1-1766978000" };
    const answering = [
      { type: OFFICE_EVENT.workStarted, actorId: coordinator, taskId: "turn", assignment: "Answers a message" },
      { type: OFFICE_EVENT.workStarted, ...plan, assignment: "shop: Plan it" },
      { type: OFFICE_EVENT.chatMessage, actorId: coordinator, text: "On it.", conversationId: null }
    ] as const;
    const said = answering.reduce(reduceOfficeEvent, replay(1));
    expect(said.turnInProgress).toBe(false);
    expect(said.desks.get(coordinator)?.status).toBe("working");

    const answered = reduceOfficeEvent(said, {
      type: OFFICE_EVENT.turnFinished,
      actorId: coordinator,
      costUsd: 0.1,
      isError: false
    });
    expect(answered.desks.get(coordinator)).toMatchObject({ status: "working", assignment: "shop: Plan it" });

    const planned = reduceOfficeEvent(answered, {
      type: OFFICE_EVENT.workFinished,
      ...plan,
      status: "completed",
      summary: "Planned.",
      usage: null,
      sessionId: null
    });
    expect(planned.desks.get(coordinator)?.status).toBe("done");
  });

  it("shows what a tool is called with, and keeps the browser's page until other work starts", () => {
    const actorId = "general-purpose";
    const office = createOfficeState(CAPTURED_FLOOR_PLAN);
    const use = (state: OfficeState, tool: string, detail?: string) =>
      reduceOfficeEvent(state, { type: OFFICE_EVENT.workTool, actorId, tool, detail });
    const opened = use(office, "mcp__browser__browser_navigate", "http://localhost:3601/cart");
    const testing = use(opened, "Bash", "Run the tests\ncargo test");

    expect(testing.desks.get(actorId)).toMatchObject({
      toolDetail: "Run the tests\ncargo test",
      browserPage: "http://localhost:3601/cart"
    });
    expect(use(testing, "Read").desks.get(actorId)?.toolDetail).toBeNull();
    const next = reduceOfficeEvent(testing, {
      type: OFFICE_EVENT.workStarted,
      actorId,
      taskId: "next",
      assignment: "Next"
    });
    expect(next.desks.get(actorId)).toMatchObject({ toolDetail: null, browserPage: null });
  });

  it("ends the work whose start came too long ago to be known", () => {
    const using = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.workTool,
      actorId: "general-purpose",
      tool: "Bash"
    });
    const finished = reduceOfficeEvent(using, {
      type: OFFICE_EVENT.workFinished,
      actorId: "general-purpose",
      taskId: "work-1-1766978000",
      status: "completed",
      summary: "Built it.",
      usage: null,
      sessionId: null
    });

    expect(finished.desks.get("general-purpose")?.status).toBe("done");
  });

  it("posts an agent's report to the chat under its own name", () => {
    const office = replay(indexAfter(OFFICE_EVENT.workFinished));

    expect(office.chat.at(-1)).toEqual({
      id: 2,
      actorId: "general-purpose",
      text: expect.stringContaining("write: refused"),
      conversationId: null
    });
  });

  it("drops the role an agent opens its message with, since the chat names the author", () => {
    const office = replay(CAPTURED_OFFICE_EVENTS.length);

    expect(office.chat.at(-1)?.text).toMatch(/^The agent found nine folders/);
  });

  it("keeps a report from a session outside the office out of the chat, but shows it at the desk", () => {
    const office = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.workFinished,
      actorId: "Explore",
      taskId: "agent-1",
      status: "completed",
      summary: "Found the floor plan service",
      usage: null,
      sessionId: "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e"
    });

    expect(office.chat).toEqual([]);
    expect(office.desks.get("Explore")?.summary).toBe("Found the floor plan service");
  });

  it("keeps a session's conversation apart from PM's, without starting PM's turn", () => {
    const office = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.chatMessage,
      actorId: "founder",
      text: "Fix the labels",
      conversationId: "session-464ad7ab"
    });

    expect(office.chat).toEqual([
      { id: 0, actorId: "founder", text: "Fix the labels", conversationId: "session-464ad7ab" }
    ]);
    expect(office.turnInProgress).toBe(false);
  });

  it("brings back the chat from before a restart without starting PM's turn", () => {
    const office = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.chatRestored,
      messages: [
        { type: OFFICE_EVENT.chatMessage, actorId: "founder", text: "Morning", conversationId: null },
        {
          type: OFFICE_EVENT.chatMessage,
          actorId: "session-464ad7ab",
          text: "Done.",
          conversationId: "session-464ad7ab"
        }
      ]
    });

    expect(office.chat.map(({ actorId, conversationId }) => [actorId, conversationId])).toEqual([
      ["founder", null],
      ["session-464ad7ab", "session-464ad7ab"]
    ]);
    expect(office.turnInProgress).toBe(false);
  });

  it("builds PM's reply from its streamed pieces until the whole message takes their place", () => {
    const streamed = [
      { type: OFFICE_EVENT.chatDelta, actorId: "pm-coordinator", text: "Morn", conversationId: null },
      { type: OFFICE_EVENT.chatDelta, actorId: "pm-coordinator", text: "ing.", conversationId: null }
    ] as const;
    const drafting = streamed.reduce(reduceOfficeEvent, createOfficeState(CAPTURED_FLOOR_PLAN));

    expect(drafting.drafts).toEqual([{ actorId: "pm-coordinator", text: "Morning.", conversationId: null }]);

    const sent = reduceOfficeEvent(drafting, {
      type: OFFICE_EVENT.chatMessage,
      actorId: "pm-coordinator",
      text: "Morning.",
      conversationId: null
    });
    expect(sent.drafts).toEqual([]);
    expect(sent.chat.at(-1)?.text).toBe("Morning.");
  });

  it("shows someone's task list as it stands, and drops it when it is emptied", () => {
    const items = [{ content: "Build it", status: "in_progress" as const }];
    const planned = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.planUpdated,
      actorId: "session-464ad7ab",
      items
    });

    expect(planned.plans).toEqual(new Map([["session-464ad7ab", items]]));
    expect(
      reduceOfficeEvent(planned, { type: OFFICE_EVENT.planUpdated, actorId: "session-464ad7ab", items: [] }).plans
    ).toEqual(new Map());
  });

  it("keeps a finished report out of the chat when it is empty", () => {
    const started = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.workFinished,
      actorId: "general-purpose",
      taskId: "task",
      status: "stopped",
      summary: "  ",
      usage: null,
      sessionId: null
    });

    expect(started.chat).toEqual([]);
  });

  it("seats an agent that arrives while the office runs", () => {
    const office = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.occupantArrived,
      occupant: { id: "plugin-helper", kind: "agent", roomId: "lobby", department: null, person: null }
    });

    expect(office.desks.get("plugin-helper")?.status).toBe("idle");
  });

  it.each(["constructor", "__proto__", "toString"])("knows nobody called %s until they have a desk", name => {
    const empty = createOfficeState(CAPTURED_FLOOR_PLAN);
    const arrived = reduceOfficeEvent(empty, {
      type: OFFICE_EVENT.occupantArrived,
      occupant: { id: name, kind: "agent", roomId: "lobby", department: null, person: null }
    });

    expect(reduceOfficeEvent(empty, { type: OFFICE_EVENT.workTool, actorId: name, tool: "Bash" })).toBe(empty);
    expect(arrived.desks.get(name)).toMatchObject({ status: "idle", occupant: { id: name } });
    expect(reduceOfficeEvent(arrived, { type: OFFICE_EVENT.occupantLeft, actorId: name }).desks).toEqual(empty.desks);
  });

  it("clears the desk of someone who left", () => {
    const office = reduceOfficeEvent(createOfficeState(CAPTURED_FLOOR_PLAN), {
      type: OFFICE_EVENT.occupantLeft,
      actorId: "general-purpose"
    });

    expect(office.desks.get("general-purpose")).toBeUndefined();
    expect([...office.desks.keys()]).toHaveLength(CAPTURED_FLOOR_PLAN.occupants.length - 1);
  });

  it("ignores events about someone the floor plan never seated", () => {
    const office = createOfficeState(CAPTURED_FLOOR_PLAN);

    expect(reduceOfficeEvent(office, { type: OFFICE_EVENT.workTool, actorId: "stranger", tool: "Read" })).toBe(office);
  });

  it("says that PM stopped until a founder writes to PM again", () => {
    const { coordinator } = CAPTURED_FLOOR_PLAN;
    const stopped = reduceOfficeEvent(replay(1), { type: OFFICE_EVENT.sessionEnded, actorId: coordinator });

    expect(stopped.pmStopped).toBe(true);
    expect(stopped.turnInProgress).toBe(false);
    expect(stopped.desks.get(coordinator)?.status).toBe("failed");

    const written = reduceOfficeEvent(stopped, {
      type: OFFICE_EVENT.chatMessage,
      actorId: `${FOUNDER_DESK_PREFIX}octocat`,
      text: "Again?",
      conversationId: null
    });

    expect(written.pmStopped).toBe(false);
    expect(written.turnInProgress).toBe(true);
  });
});
