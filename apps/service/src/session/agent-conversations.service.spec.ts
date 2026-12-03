import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { OfficeEvent } from "@agent-office/api";
import type { SDKTaskStartedMessage } from "@anthropic-ai/claude-agent-sdk";
import { describe, expect, it, vi } from "vitest";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { OfficeWorkTracker } from "../events/office-work-tracker.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { buildFloorPlan } from "../floor-plan/utils/build-floor-plan";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { OfficeHistoryService } from "../history/office-history.service";
import { FAKE_OFFICE_TOOLS } from "../roster/testing/fake-office-tools";
import { AgentConversationsService } from "./agent-conversations.service";
import { FakeAgentSession } from "./testing/fake-agent-session";
import type { StartAgentSessionParams } from "./types/start-agent-session";
import { WriterQueues } from "./writer-queues.service";

const taskStarted = {
  uuid: "00000000-0000-0000-0000-000000000000",
  session_id: "devops-session-1",
  type: "system",
  subtype: "task_started",
  task_id: "task-1",
  description: "Check the ports",
  prompt: "Check the ports"
} satisfies SDKTaskStartedMessage;

const CONFIG = {
  writers: {
    "hr-policy": { paths: ["docs/departments"], programs: ["git"], commands: [], cleanCheckout: true }
  }
};

const startService = (savedSessionId?: string, checkoutReasons: { current: string[] } = { current: [] }) => {
  const sessions: FakeAgentSession[] = [];
  const start = (params: StartAgentSessionParams) => {
    const session = new FakeAgentSession([taskStarted]);
    sessions.push(session);
    return session.start(params);
  };
  const historyDirectory = mkdtempSync(join(tmpdir(), "office-history-"));
  const history = new OfficeHistoryService(historyDirectory);
  if (savedSessionId) {
    history.writeAgentSessionId("devops-engineer", savedSessionId);
  }
  const floorPlan = new FloorPlanService();
  floorPlan.furnish(
    buildFloorPlan(
      { rooms: { devops: ["devops"], hr: ["hr"] } },
      { id: "pm-coordinator", department: "pm", person: null },
      [
        { id: "devops-engineer", department: "devops", person: null },
        { id: "hr-policy", department: "hr", person: null }
      ]
    )
  );
  const events = new OfficeEventBus();
  const published: OfficeEvent[] = [];
  events.stream().subscribe(event => published.push(event));
  const tracker = new OfficeWorkTracker(events);
  const writerQueues = new WriterQueues(CONFIG, tracker, async () => checkoutReasons.current, events, floorPlan);
  const service = new AgentConversationsService(
    start,
    "/workspace",
    CONFIG,
    { PATH: "/bin" },
    floorPlan,
    events,
    history,
    async sessionId => sessionId === savedSessionId,
    new ChatImageStoreService(historyDirectory),
    writerQueues,
    FAKE_OFFICE_TOOLS
  );
  const startWork = (actorId: string) =>
    events.publish({ type: "work.started", actorId, taskId: "other-task", assignment: "Other work" });
  const finishWork = (actorId: string) =>
    events.publish({
      type: "work.finished",
      actorId,
      taskId: "other-task",
      status: "completed",
      summary: "",
      usage: null,
      sessionId: null
    });

  return { service, sessions, history, published, startWork, finishWork };
};

describe("AgentConversationsService", () => {
  it("starts the agent in a session of its own, says the message in its conversation and sets it to work", async () => {
    const { service, sessions, published } = await startService();

    await service.send("devops-engineer", "founder-octocat", "Check the ports");

    expect(sessions).toHaveLength(1);
    expect(sessions[0]?.options).toMatchObject({
      agent: "devops-engineer",
      cwd: "/workspace",
      resume: undefined,
      settings: { env: { CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH: "1" } }
    });
    expect(published).toContainEqual({
      type: "chat.message",
      actorId: "founder-octocat",
      text: "Check the ports",
      conversationId: "devops-engineer"
    });
    expect(published).toContainEqual(
      expect.objectContaining({ type: "work.started", actorId: "devops-engineer", assignment: "Check the ports" })
    );
    await vi.waitFor(() =>
      expect(sessions[0]?.prompts.map(({ message }) => message.content)).toEqual(["Check the ports"])
    );
  });

  it("keeps one session per agent for its next messages, and saves its id for a restart", async () => {
    const { service, sessions, history } = await startService();

    await service.send("devops-engineer", "founder-octocat", "Check the ports");
    await service.send("devops-engineer", "founder-octocat", "And the env file names");

    expect(sessions).toHaveLength(1);
    await vi.waitFor(() => expect(sessions[0]?.prompts).toHaveLength(2));
    expect(history.readAgentSessionId("devops-engineer")).toBe("devops-session-1");
  });

  it("resumes the agent's saved session, so it keeps the conversation across a restart", async () => {
    const { service, sessions } = await startService("devops-before");

    await service.send("devops-engineer", "founder-octocat", "Still there?");

    expect(sessions[0]?.options?.resume).toBe("devops-before");
  });

  describe("HR's requests", () => {
    const hrMessages = (published: OfficeEvent[]) =>
      published.filter(event => event.type === "chat.message" && event.actorId === "hr-policy");

    it("holds a request while another actor is working, says what it waits for, and starts nothing", async () => {
      const { service, sessions, published, startWork } = startService();
      startWork("programming-backend");

      await service.send("hr-policy", "founder-octocat", "Add a legal role");

      expect(sessions).toHaveLength(0);
      expect(published).toContainEqual(expect.objectContaining({ type: "chat.message", actorId: "founder-octocat" }));
      expect(published.filter(({ type }) => type === "work.started")).toHaveLength(1);
      expect(hrMessages(published)).toEqual([
        {
          type: "chat.message",
          actorId: "hr-policy",
          text: "I will start once nothing else is working and the checkout is clean and pushed. Waiting for: programming-backend is working.",
          conversationId: "hr-policy"
        }
      ]);
    });

    it("holds a request while the checkout is not clean and pushed", async () => {
      const { service, sessions, published } = startService(undefined, {
        current: ["the checkout has uncommitted changes", "the branch has no upstream"]
      });

      await service.send("hr-policy", "founder-octocat", "Add a legal role");

      expect(sessions).toHaveLength(0);
      expect(hrMessages(published)).toContainEqual(
        expect.objectContaining({
          text: expect.stringContaining(
            "Waiting for: the checkout has uncommitted changes; the branch has no upstream."
          )
        })
      );
    });

    it("delivers the held requests, in order, once the office is free", async () => {
      const { service, sessions, published, startWork, finishWork } = startService();
      startWork("programming-backend");
      await service.send("hr-policy", "founder-octocat", "First request");
      await service.send("hr-policy", "founder-octocat", "Second request");

      finishWork("programming-backend");

      await vi.waitFor(() => expect(sessions).toHaveLength(1));
      await vi.waitFor(() =>
        expect(sessions[0]?.prompts.map(({ message }) => message.content)).toEqual(["First request", "Second request"])
      );
      const assignments = published.flatMap(event =>
        event.type === "work.started" && event.actorId === "hr-policy" ? [event.assignment] : []
      );
      expect(assignments).toEqual(["First request", "Second request"]);
    });

    it("looks again on an interval while a request is held, since the checkout changes without an event", async () => {
      vi.useFakeTimers();
      try {
        const checkout = { current: ["the branch has commits that are not pushed"] };
        const { service, sessions } = startService(undefined, checkout);

        await service.send("hr-policy", "founder-octocat", "Add a legal role");
        checkout.current = [];
        await vi.advanceTimersByTimeAsync(15_000);

        expect(sessions).toHaveLength(1);
      } finally {
        vi.useRealTimers();
      }
    });

    it("lets a request through at once when HR is already working", async () => {
      const { service, sessions, startWork } = startService(undefined, {
        current: ["the checkout has uncommitted changes"]
      });
      startWork("hr-policy");

      await service.send("hr-policy", "founder-octocat", "And one more thing");

      expect(sessions).toHaveLength(1);
    });

    it("starts a request at once when the office is free", async () => {
      const { service, sessions, published } = startService();

      await service.send("hr-policy", "founder-octocat", "Add a legal role");

      expect(sessions).toHaveLength(1);
      expect(sessions[0]?.options).toMatchObject({ agent: "hr-policy" });
      expect(hrMessages(published)).toEqual([]);
    });

    it("never holds another agent's request", async () => {
      const { service, sessions, startWork } = startService(undefined, {
        current: ["the checkout has uncommitted changes"]
      });
      startWork("programming-backend");

      await service.send("devops-engineer", "founder-octocat", "Check the ports");

      expect(sessions).toHaveLength(1);
    });
  });
});
