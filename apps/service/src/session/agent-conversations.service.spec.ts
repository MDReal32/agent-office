import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { SDKTaskStartedMessage } from "@anthropic-ai/claude-agent-sdk";
import type { OfficeEvent } from "@example-org/office-api";
import { describe, expect, it, vi } from "vitest";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { buildFloorPlan } from "../floor-plan/utils/build-floor-plan";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { OfficeHistoryService } from "../history/office-history.service";
import { AgentConversationsService } from "./agent-conversations.service";
import { FakeAgentSession } from "./testing/fake-agent-session";
import type { StartAgentSessionParams } from "./types/start-agent-session";

const taskStarted = {
  uuid: "00000000-0000-0000-0000-000000000000",
  session_id: "devops-session-1",
  type: "system",
  subtype: "task_started",
  task_id: "task-1",
  description: "Check the ports",
  prompt: "Check the ports"
} satisfies SDKTaskStartedMessage;

const startService = (savedSessionId?: string) => {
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
  floorPlan.furnish(buildFloorPlan(["devops-engineer"], [{ department: "devops", role: "engineer" }], {}));
  const events = new OfficeEventBus();
  const published: OfficeEvent[] = [];
  events.stream().subscribe(event => published.push(event));
  const service = new AgentConversationsService(
    start,
    "/workspace",
    { PATH: "/bin" },
    floorPlan,
    events,
    history,
    async sessionId => sessionId === savedSessionId,
    new ChatImageStoreService(historyDirectory)
  );

  return { service, sessions, history, published };
};

describe("AgentConversationsService", () => {
  it("starts the agent in a session of its own, says the message in its conversation and sets it to work", async () => {
    const { service, sessions, published } = await startService();

    await service.send("devops-engineer", "founder-root", "Check the ports");

    expect(sessions).toHaveLength(1);
    expect(sessions[0]?.options).toMatchObject({ agent: "devops-engineer", cwd: "/workspace", resume: undefined });
    expect(published).toContainEqual({
      type: "chat.message",
      actorId: "founder-root",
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

    await service.send("devops-engineer", "founder-root", "Check the ports");
    await service.send("devops-engineer", "founder-root", "And the env file names");

    expect(sessions).toHaveLength(1);
    await vi.waitFor(() => expect(sessions[0]?.prompts).toHaveLength(2));
    expect(history.readAgentSessionId("devops-engineer")).toBe("devops-session-1");
  });

  it("resumes the agent's saved session, so it keeps the conversation across a restart", async () => {
    const { service, sessions } = await startService("devops-before");

    await service.send("devops-engineer", "founder-root", "Still there?");

    expect(sessions[0]?.options?.resume).toBe("devops-before");
  });
});
