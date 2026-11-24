import { existsSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { CanUseTool, SDKMessage, SDKTaskStartedMessage } from "@anthropic-ai/claude-agent-sdk";
import { firstValueFrom, take, toArray } from "rxjs";
import { describe, expect, it, vi } from "vitest";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { ChatImageStoreService } from "../history/chat-image-store.service";
import { CHAT_IMAGES_DIRECTORY } from "../history/const";
import { OfficeHistoryService } from "../history/office-history.service";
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

interface StartOptions {
  savedSessionId?: string;
  savedSessionExists?: boolean;
}

const startService = async (replies: SDKMessage[] = [], options: StartOptions = {}) => {
  const fake = new FakeAgentSession(replies);
  const floorPlan = new FloorPlanService();
  const events = new OfficeEventBus();
  const historyDirectory = mkdtempSync(join(tmpdir(), "office-history-"));
  const history = new OfficeHistoryService(historyDirectory);
  if (options.savedSessionId) {
    history.writePmSessionId(options.savedSessionId);
  }
  const service = new OfficeSessionService(
    fake.start,
    "/workspace",
    { PATH: "/bin" },
    floorPlan,
    events,
    history,
    async () => options.savedSessionExists ?? false,
    new ChatImageStoreService(historyDirectory)
  );
  await service.onApplicationBootstrap();

  return { fake, floorPlan, events, service, history, historyDirectory };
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

  it("keeps the founder's images, names them in the chat, and hands them to PM before the text", async () => {
    const { fake, events, service, historyDirectory } = await startService();
    const published = firstValueFrom(events.stream());
    const image = { mediaType: "image/png" as const, data: Buffer.from("a picture").toString("base64") };

    service.send("What is wrong here?", [image]);

    const message = await published;
    const imageIds = message.type === "chat.message" ? (message.imageIds ?? []) : [];
    expect(imageIds).toEqual([expect.stringMatching(/^[0-9a-f]{64}\.png$/)]);
    expect(existsSync(join(historyDirectory, CHAT_IMAGES_DIRECTORY, imageIds[0] ?? ""))).toBe(true);
    await vi.waitFor(() => expect(fake.prompts).toHaveLength(1));
    expect(fake.prompts[0]?.message.content).toEqual([
      { type: "image", source: { type: "base64", media_type: "image/png", data: image.data } },
      { type: "text", text: "What is wrong here?" }
    ]);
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

  it("starts a new PM session when none was saved, and saves the one Claude Code starts", async () => {
    const { fake, history, service } = await startService([taskStarted]);
    service.send("Morning");

    expect(fake.options?.resume).toBeUndefined();
    await vi.waitFor(() => expect(history.readPmSessionId()).toBe("session-1"));
  });

  it("resumes PM's saved session, so PM keeps the conversation across a restart", async () => {
    const { fake } = await startService([], { savedSessionId: "pm-before", savedSessionExists: true });

    expect(fake.options?.resume).toBe("pm-before");
  });

  it("starts a new PM session when Claude Code no longer has the saved one", async () => {
    const { fake } = await startService([], { savedSessionId: "pm-gone", savedSessionExists: false });

    expect(fake.options?.resume).toBeUndefined();
  });
});
