import type { CanUseTool, SDKMessage, SDKTaskStartedMessage } from "@anthropic-ai/claude-agent-sdk";
import { firstValueFrom, take, toArray } from "rxjs";
import { describe, expect, it, vi } from "vitest";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { OfficeSessionService } from "./office-session.service";
import { FakeAgentSession } from "./testing/fake-agent-session";

const taskStarted = {
  uuid: "00000000-0000-0000-0000-000000000000",
  session_id: "session-1",
  type: "system",
  subtype: "task_started",
  task_id: "task-1",
  description: "Check the brief",
  subagent_type: "ba-assistant",
  prompt: "Check the brief"
} satisfies SDKTaskStartedMessage;

const startService = async (replies: SDKMessage[] = []) => {
  const fake = new FakeAgentSession(replies);
  const floorPlan = new FloorPlanService();
  const events = new OfficeEventBus();
  const service = new OfficeSessionService(fake.start, "/workspace", { PATH: "/bin" }, floorPlan, events);
  await service.onApplicationBootstrap();

  return { fake, floorPlan, events, service };
};

describe("OfficeSessionService", () => {
  it("starts one session from the workspace root, read-only and with the project settings only", async () => {
    const { fake } = await startService();

    expect(fake.options).toMatchObject({
      cwd: "/workspace",
      env: { PATH: "/bin" },
      settingSources: ["project"],
      permissionMode: "default",
      agentProgressSummaries: true
    });
  });

  it("furnishes the floor plan from the agents the session loaded", async () => {
    const { floorPlan } = await startService();

    expect(floorPlan.current().occupants).toContainEqual({
      id: "Explore",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    });
  });

  it("posts the founder's message to the chat, hands it to PM, and relays what PM's agents do", async () => {
    const { fake, events, service } = await startService([taskStarted]);
    const published = firstValueFrom(events.stream().pipe(take(2), toArray()));

    service.send("Check the brief for LMG-1");

    expect(await published).toEqual([
      { type: "chat.message", actorId: "founder", text: "Check the brief for LMG-1", conversationId: null },
      expect.objectContaining({ type: "work.started", actorId: "ba-assistant", taskId: "task-1" })
    ]);
    expect(fake.prompts.map(({ message }) => message.content)).toEqual(["Check the brief for LMG-1"]);
  });

  it("asks PM to start an agent the founder addresses with @, and shows the message as written", async () => {
    const { fake, events, service } = await startService();
    const published = firstValueFrom(events.stream());

    service.send("@Explore where are the desks seated?");

    expect(await published).toEqual({
      type: "chat.message",
      actorId: "founder",
      text: "@Explore where are the desks seated?",
      conversationId: null
    });
    await vi.waitFor(() => expect(fake.prompts).toHaveLength(1));
    expect(fake.prompts[0]?.message.content).toContain("Start the Explore agent");
    expect(fake.prompts[0]?.message.content).toMatch(/@Explore where are the desks seated\?$/);
  });

  it("denies a tool call that needs approval and shows who asked", async () => {
    const { fake, events } = await startService();
    const canUseTool = fake.options?.canUseTool as CanUseTool;
    const denied = firstValueFrom(events.stream());

    const decision = await canUseTool(
      "Edit",
      {},
      { signal: new AbortController().signal, toolUseID: "t", requestId: "r" }
    );

    expect(decision).toMatchObject({ behavior: "deny" });
    expect(await denied).toEqual({ type: "permission.denied", actorId: "pm-coordinator", tool: "Edit" });
  });

  it("closes the session on shutdown", async () => {
    const { fake, service } = await startService();

    service.onApplicationShutdown();

    expect(fake.closed).toBe(true);
  });

  it("reports the session ended when Claude Code stops", async () => {
    const { events, service } = await startService();
    const ended = vi.fn();
    events.stream().subscribe(ended);

    service.onApplicationShutdown();
    await vi.waitFor(() => expect(ended).toHaveBeenCalledWith({ type: "session.ended", reason: "closed" }));
  });
});
