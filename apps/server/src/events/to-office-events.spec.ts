import type {
  SDKCompactBoundaryMessage,
  SDKPartialAssistantMessage,
  SDKTaskNotificationMessage,
  SDKTaskProgressMessage,
  SDKTaskStartedMessage
} from "@anthropic-ai/claude-agent-sdk";
import { beforeEach, describe, expect, it } from "vitest";

import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { buildFloorPlan } from "../floor-plan/utils/build-floor-plan";
import { TaskRegistry } from "./task-registry";
import { toOfficeEvents } from "./to-office-events";
import type { MappingContext } from "./types/mapping-context";
import type { SessionLead } from "./types/session-lead";

const PM_LEAD: SessionLead = { actorId: "pm-coordinator", conversationId: null };

const envelope = { uuid: "00000000-0000-0000-0000-000000000000", session_id: "session-1" } as const;

const taskStarted = (subagentType: string | undefined) =>
  ({
    ...envelope,
    type: "system",
    subtype: "task_started",
    task_id: "task-1",
    tool_use_id: "toolu-agent-1",
    description: "Review the schema",
    subagent_type: subagentType,
    prompt: "Review apps/server/db.dbml against the migrations"
  }) satisfies SDKTaskStartedMessage;

const taskProgress = {
  ...envelope,
  type: "system",
  subtype: "task_progress",
  task_id: "task-1",
  description: "Review the schema",
  usage: { total_tokens: 1200, tool_uses: 3, duration_ms: 4000 },
  last_tool_name: "Read",
  summary: "Reading migration 0001"
} satisfies SDKTaskProgressMessage;

const taskNotification = {
  ...envelope,
  type: "system",
  subtype: "task_notification",
  task_id: "task-1",
  status: "completed",
  output_file: "task-1.output",
  summary: "Approved",
  usage: { total_tokens: 5000, tool_uses: 9, duration_ms: 30000 }
} satisfies SDKTaskNotificationMessage;

const compactBoundary = {
  ...envelope,
  type: "system",
  subtype: "compact_boundary",
  compact_metadata: { trigger: "auto", pre_tokens: 180000 }
} satisfies SDKCompactBoundaryMessage;

describe("toOfficeEvents", () => {
  let context: MappingContext;

  beforeEach(() => {
    const floorPlan = new FloorPlanService();
    floorPlan.furnish(
      buildFloorPlan(
        { rooms: { architect: ["architect"] } },
        { id: "pm-coordinator", department: "pm", person: null },
        [{ id: "architect-reviewer", department: "architect", person: null }]
      )
    );
    context = { lead: PM_LEAD, tasks: new TaskRegistry(), seatAgent: agentName => floorPlan.seat(agentName) };
  });

  it("starts work at the desk of the agent PM started", () => {
    expect(toOfficeEvents(taskStarted("architect-reviewer"), context)).toEqual([
      {
        type: "work.started",
        actorId: "architect-reviewer",
        taskId: "task-1",
        assignment: "Review apps/server/db.dbml against the migrations"
      }
    ]);
  });

  it("seats an agent the roster did not list in the lobby before it starts", () => {
    expect(toOfficeEvents(taskStarted("Explore"), context)).toEqual([
      {
        type: "occupant.arrived",
        occupant: { id: "Explore", kind: "agent", roomId: "lobby", department: null, person: null }
      },
      expect.objectContaining({ type: "work.started", actorId: "Explore" })
    ]);
  });

  it("ignores a task that is no agent, such as a background shell", () => {
    expect(toOfficeEvents(taskStarted(undefined), context)).toEqual([]);
  });

  it("reports progress and the finish for the agent that runs the task", () => {
    toOfficeEvents(taskStarted("architect-reviewer"), context);

    expect(toOfficeEvents(taskProgress, context)).toEqual([
      {
        type: "work.progressed",
        actorId: "architect-reviewer",
        taskId: "task-1",
        summary: "Reading migration 0001",
        tool: "Read",
        usage: { totalTokens: 1200, toolUses: 3, durationMs: 4000 }
      }
    ]);
    expect(toOfficeEvents(taskNotification, context)).toEqual([
      {
        type: "work.finished",
        actorId: "architect-reviewer",
        taskId: "task-1",
        status: "completed",
        summary: "Approved",
        usage: { totalTokens: 5000, toolUses: 9, durationMs: 30000 },
        sessionId: null
      }
    ]);
  });

  it("starts a role that another role called at the called role's own desk", () => {
    toOfficeEvents(taskStarted("Explore"), context);
    const calledTask = {
      ...taskStarted("architect-reviewer"),
      task_id: "task-2",
      tool_use_id: "toolu-agent-2",
      prompt: "Review the schema change on http://localhost:3000",
      spawn_depth: 2,
      parent_task_id: "task-1"
    } satisfies SDKTaskStartedMessage;

    expect(toOfficeEvents(calledTask, context)).toEqual([
      {
        type: "work.started",
        actorId: "architect-reviewer",
        taskId: "task-2",
        assignment: "Review the schema change on http://localhost:3000"
      }
    ]);
    expect(toOfficeEvents({ ...taskProgress, task_id: "task-2" }, context)).toEqual([
      expect.objectContaining({ type: "work.progressed", actorId: "architect-reviewer", taskId: "task-2" })
    ]);
  });

  it("drops progress for a task it never saw start", () => {
    expect(toOfficeEvents(taskProgress, context)).toEqual([]);
  });

  it("draws nothing for a message the office does not use", () => {
    expect(toOfficeEvents(compactBoundary, context)).toEqual([]);
  });

  it("streams PM's reply as it is written, and nothing of thinking or a subagent's stream", () => {
    const streamed = (parentToolUseId: string | null, event: SDKPartialAssistantMessage["event"]) =>
      ({
        ...envelope,
        type: "stream_event",
        parent_tool_use_id: parentToolUseId,
        event
      }) satisfies SDKPartialAssistantMessage;
    const delta = (parentToolUseId: string | null, text: string) =>
      streamed(parentToolUseId, { type: "content_block_delta", index: 0, delta: { type: "text_delta", text } });
    const thinking = streamed(null, {
      type: "content_block_delta",
      index: 0,
      delta: { type: "thinking_delta", thinking: "hmm", estimated_tokens: 1 }
    });

    expect(toOfficeEvents(delta(null, "Morn"), context)).toEqual([
      { type: "chat.delta", actorId: "pm-coordinator", text: "Morn", conversationId: null }
    ]);
    expect(toOfficeEvents(thinking, context)).toEqual([]);
    expect(toOfficeEvents(delta("toolu_1", "notes"), context)).toEqual([]);
  });
});
