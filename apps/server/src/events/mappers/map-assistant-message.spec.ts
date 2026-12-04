import { beforeEach, describe, expect, it } from "vitest";

import { FloorPlanService } from "../../floor-plan/floor-plan.service";
import { buildFloorPlan } from "../../floor-plan/utils/build-floor-plan";
import { TaskRegistry } from "../task-registry";
import type { AssistantReply } from "../types/assistant-reply";
import type { MappingContext } from "../types/mapping-context";
import type { SessionLead } from "../types/session-lead";
import { mapAssistantMessage } from "./map-assistant-message";

const PM_LEAD: SessionLead = { actorId: "pm-coordinator", conversationId: null };

type ContentBlock = AssistantReply["message"]["content"][number];

const textBlock = (text: string) => ({ type: "text", text, citations: null }) satisfies ContentBlock;

const toolUseBlock = (id: string, name: string) => ({ type: "tool_use", id, name, input: {} }) satisfies ContentBlock;

const reply = (parentToolUseId: string | null, content: ContentBlock[]) =>
  ({ parent_tool_use_id: parentToolUseId, message: { content } }) satisfies AssistantReply;

describe("mapAssistantMessage", () => {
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

  it("turns PM's own text into chat and its tool calls into tool events", () => {
    const message = reply(null, [textBlock("Starting the architect."), toolUseBlock("toolu-agent-1", "Agent")]);

    expect(mapAssistantMessage(message, context)).toEqual([
      { type: "chat.message", actorId: "pm-coordinator", text: "Starting the architect.", conversationId: null },
      { type: "work.tool", actorId: "pm-coordinator", tool: "Agent" }
    ]);
  });

  it("shows a subagent's tool calls at its desk, and keeps its working notes out of the chat", () => {
    context.tasks.register("task-1", "toolu-agent-1", "architect-reviewer");
    const message = reply("toolu-agent-1", [
      textBlock("Let me read the table files."),
      toolUseBlock("toolu-read-1", "Read")
    ]);

    expect(mapAssistantMessage(message, context)).toEqual([
      { type: "work.tool", actorId: "architect-reviewer", tool: "Read" }
    ]);
  });

  it("shows a call from one subagent to another at the caller's desk, and the called one's tools at its own", () => {
    context.tasks.register("task-1", "toolu-agent-1", "programming-backend");
    context.tasks.register("task-2", "toolu-agent-2", "qa-e2e");

    expect(mapAssistantMessage(reply("toolu-agent-1", [toolUseBlock("toolu-agent-2", "Agent")]), context)).toEqual([
      { type: "work.tool", actorId: "programming-backend", tool: "Agent" }
    ]);
    expect(mapAssistantMessage(reply("toolu-agent-2", [toolUseBlock("toolu-bash-1", "Bash")]), context)).toEqual([
      { type: "work.tool", actorId: "qa-e2e", tool: "Bash" }
    ]);
  });

  it("drops a subagent message whose agent it never saw start", () => {
    const message = reply("toolu-unknown", [toolUseBlock("toolu-read-1", "Read")]);

    expect(mapAssistantMessage(message, context)).toEqual([]);
  });
});
