import type { Occupant } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { toActivityEvents } from "./to-activity-events";
import type { ActivityContext } from "./types/activity-context";

const SESSION_ID = "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e";

const createContext = (seatedIds: string[]) => {
  const seated = new Set(seatedIds);
  const seatIn = (roomId: string) => (id: string) => {
    const occupant: Occupant = { id, kind: "agent", roomId, department: null, person: null };
    const arrived = !seated.has(id);
    seated.add(id);

    return { occupant, arrived };
  };
  const context: ActivityContext = {
    handbacks: new Map(),
    said: new Map(),
    plans: new Map(),
    saveImage: ({ mediaType, data }) => `${data}.${mediaType.split("/")[1]}`,
    seatAgent: seatIn("lobby"),
    seatSession: seatIn("management")
  };

  return context;
};

describe("toActivityEvents", () => {
  it("seats a new session at its own desk in management and sets it to work on the prompt", () => {
    const events = toActivityEvents(
      { hook_event_name: "UserPromptSubmit", session_id: SESSION_ID, prompt_id: "prompt-1", prompt: "Fix the labels" },
      createContext([])
    );

    expect(events).toEqual([
      { type: "occupant.arrived", occupant: expect.objectContaining({ id: "session-464ad7ab", roomId: "management" }) },
      { type: "chat.message", actorId: "session-464ad7ab", text: "Fix the labels", conversationId: "session-464ad7ab" },
      { type: "work.started", actorId: "session-464ad7ab", taskId: "prompt-1", assignment: "Fix the labels" }
    ]);
  });

  it("keeps the images sent with a prompt and names them on the founder's message", () => {
    const events = toActivityEvents(
      {
        hook_event_name: "UserPromptSubmit",
        session_id: SESSION_ID,
        prompt: "Here it is",
        prompt_images: [{ mediaType: "image/png", data: "c2NyZWVu" }]
      },
      createContext(["session-464ad7ab"])
    );

    expect(events).toContainEqual({
      type: "chat.message",
      actorId: "session-464ad7ab",
      text: "Here it is",
      conversationId: "session-464ad7ab",
      imageIds: ["c2NyZWVu.png"]
    });
  });

  it("ignores a prompt Claude Code put into the session by itself, such as a subagent's report", () => {
    const context = createContext(["session-464ad7ab"]);
    const injected = [
      'Another Claude session sent a message:\n<agent-message from="agent-1">Report</agent-message>',
      "<task-notification>\n<task-id>agent-1</task-id>\n</task-notification>"
    ];

    for (const prompt of injected) {
      expect(
        toActivityEvents({ hook_event_name: "UserPromptSubmit", session_id: SESSION_ID, prompt }, context)
      ).toEqual([]);
    }
  });

  it("shows a tool at the session's desk, or at the desk of the subagent that used it", () => {
    const context = createContext(["session-464ad7ab", "Explore"]);

    expect(
      toActivityEvents(
        { hook_event_name: "PreToolUse", session_id: SESSION_ID, tool_name: "Bash", tool_use_id: "toolu_1" },
        context
      )
    ).toEqual([{ type: "work.tool", actorId: "session-464ad7ab", tool: "Bash" }]);
    expect(
      toActivityEvents(
        {
          hook_event_name: "PreToolUse",
          session_id: SESSION_ID,
          agent_id: "agent-1",
          agent_type: "Explore",
          tool_name: "Grep",
          tool_use_id: "toolu_2"
        },
        context
      )
    ).toEqual([{ type: "work.tool", actorId: "Explore", tool: "Grep" }]);
  });

  it("sets a subagent to work on its prompt when the session starts it, a general-purpose one when none is named", () => {
    const context = createContext(["session-464ad7ab", "programming-frontend", "general-purpose"]);

    expect(
      toActivityEvents(
        {
          hook_event_name: "PreToolUse",
          session_id: SESSION_ID,
          tool_name: "Agent",
          tool_use_id: "toolu_3",
          tool_input: { subagent_type: "programming-frontend", prompt: "Wrap long labels", description: "Labels" }
        },
        context
      )
    ).toEqual([
      { type: "work.tool", actorId: "session-464ad7ab", tool: "Agent" },
      { type: "work.started", actorId: "programming-frontend", taskId: "toolu_3", assignment: "Wrap long labels" }
    ]);
    expect(
      toActivityEvents(
        {
          hook_event_name: "PreToolUse",
          session_id: SESSION_ID,
          tool_name: "Agent",
          tool_use_id: "toolu_4",
          tool_input: { description: "Look around" }
        },
        context
      ).at(-1)
    ).toEqual({ type: "work.started", actorId: "general-purpose", taskId: "toolu_4", assignment: "Look around" });
  });

  it("shows a role that calls another at its own desk, and sets the called role to work at its desk", () => {
    const context = createContext(["session-464ad7ab", "programming-backend", "qa-e2e"]);

    expect(
      toActivityEvents(
        {
          hook_event_name: "PreToolUse",
          session_id: SESSION_ID,
          agent_id: "agent-1",
          agent_type: "programming-backend",
          tool_name: "Agent",
          tool_use_id: "toolu_5",
          tool_input: { subagent_type: "qa-e2e", prompt: "Test the labels on http://localhost:3000" }
        },
        context
      )
    ).toEqual([
      { type: "work.tool", actorId: "programming-backend", tool: "Agent" },
      {
        type: "work.started",
        actorId: "qa-e2e",
        taskId: "toolu_5",
        assignment: "Test the labels on http://localhost:3000"
      }
    ]);
  });

  it("finishes a subagent with the report it handed back rather than its closing text", () => {
    const context = createContext(["Explore"]);
    toActivityEvents(
      {
        hook_event_name: "PreToolUse",
        session_id: SESSION_ID,
        agent_id: "agent-1",
        agent_type: "Explore",
        tool_name: "SubagentHandback",
        tool_use_id: "toolu_5",
        tool_input: { message: "The office service seats agents in floor-plan.service.ts" }
      },
      context
    );

    expect(
      toActivityEvents(
        {
          hook_event_name: "SubagentStop",
          session_id: SESSION_ID,
          agent_id: "agent-1",
          agent_type: "Explore",
          last_assistant_message: "Done."
        },
        context
      )
    ).toEqual([
      {
        type: "work.finished",
        actorId: "Explore",
        taskId: "agent-1",
        status: "completed",
        summary: "The office service seats agents in floor-plan.service.ts",
        usage: null,
        sessionId: SESSION_ID
      }
    ]);
    expect(context.handbacks.size).toBe(0);
  });

  it("ignores Claude Code's own internal agents, which stop with no agent type", () => {
    expect(
      toActivityEvents(
        { hook_event_name: "SubagentStop", session_id: SESSION_ID, agent_id: "agent-2", agent_type: "" },
        createContext([])
      )
    ).toEqual([]);
  });

  it("ends a session's turn at its desk and in its conversation with its closing text, or failed when the API stopped it", () => {
    const context = createContext(["session-464ad7ab"]);

    expect(
      toActivityEvents(
        { hook_event_name: "Stop", session_id: SESSION_ID, last_assistant_message: "Labels fit now." },
        context
      )
    ).toEqual([
      {
        type: "chat.message",
        actorId: "session-464ad7ab",
        text: "Labels fit now.",
        conversationId: "session-464ad7ab"
      },
      {
        type: "work.finished",
        actorId: "session-464ad7ab",
        taskId: SESSION_ID,
        status: "completed",
        summary: "Labels fit now.",
        usage: null,
        sessionId: SESSION_ID
      }
    ]);
    expect(toActivityEvents({ hook_event_name: "StopFailure", session_id: SESSION_ID }, context)).toEqual([
      expect.objectContaining({ type: "work.finished", status: "failed", summary: "" })
    ]);
  });

  it("says what the session wrote between its tool calls in its conversation once, and not again when the turn ends", () => {
    const context = createContext(["session-464ad7ab"]);
    const toolUsed = (toolUseId: string) =>
      toActivityEvents(
        {
          hook_event_name: "PreToolUse",
          session_id: SESSION_ID,
          tool_name: "Bash",
          tool_use_id: toolUseId,
          assistant_message_id: "msg_1",
          assistant_text: "Checks pass. Restarting the service."
        },
        context
      );

    expect(toolUsed("toolu_1")).toEqual([
      {
        type: "chat.message",
        actorId: "session-464ad7ab",
        text: "Checks pass. Restarting the service.",
        conversationId: "session-464ad7ab"
      },
      { type: "work.tool", actorId: "session-464ad7ab", tool: "Bash" }
    ]);
    expect(toolUsed("toolu_2")).toEqual([{ type: "work.tool", actorId: "session-464ad7ab", tool: "Bash" }]);
    expect(
      toActivityEvents(
        {
          hook_event_name: "Stop",
          session_id: SESSION_ID,
          last_assistant_message: "Checks pass. Restarting the service."
        },
        context
      ).map(({ type }) => type)
    ).toEqual(["work.finished"]);
  });

  it("does not say again what the session said before the office restarted, read back from the chat history", () => {
    const context = createContext(["session-464ad7ab"]);
    context.said.set("session-464ad7ab", { messageId: null, text: "Checks pass. Restarting the service." });
    const toolUsed = (messageId: string, text: string) =>
      toActivityEvents(
        {
          hook_event_name: "PreToolUse",
          session_id: SESSION_ID,
          tool_name: "Bash",
          tool_use_id: `toolu_${messageId}`,
          assistant_message_id: messageId,
          assistant_text: text
        },
        context
      ).map(({ type }) => type);

    expect(toolUsed("msg_1", "Checks pass. Restarting the service.")).toEqual(["work.tool"]);
    expect(toolUsed("msg_2", "The service is back.")).toEqual(["chat.message", "work.tool"]);
  });

  it("shows the session's task list as its plan tools change it, checks it off on wrap-up and clears it on the next prompt", () => {
    const context = createContext(["session-464ad7ab"]);
    const planTool = (toolName: string, toolInput: object = {}) =>
      toActivityEvents(
        {
          hook_event_name: "PreToolUse",
          session_id: SESSION_ID,
          tool_name: toolName,
          tool_use_id: `toolu_${toolName}`,
          tool_input: toolInput
        },
        context
      ).filter(({ type }) => type === "plan.updated");

    expect(
      planTool("mcp__ccd_turn__update_plan", {
        items: [
          { content: "Build it", status: "in_progress" },
          { content: "Check it", status: "pending" }
        ]
      })
    ).toEqual([
      {
        type: "plan.updated",
        actorId: "session-464ad7ab",
        items: [
          { content: "Build it", status: "in_progress" },
          { content: "Check it", status: "pending" }
        ]
      }
    ]);
    expect(planTool("mcp__ccd_turn__update_plan", { advance: true })[0]).toMatchObject({
      items: [{ status: "completed" }, { status: "in_progress" }]
    });
    expect(planTool("mcp__ccd_turn__wrap_up")[0]).toMatchObject({
      items: [{ status: "completed" }, { status: "completed" }]
    });
    expect(planTool("Bash")).toEqual([]);
    expect(
      toActivityEvents({ hook_event_name: "UserPromptSubmit", session_id: SESSION_ID, prompt: "Next" }, context).filter(
        ({ type }) => type === "plan.updated"
      )
    ).toEqual([{ type: "plan.updated", actorId: "session-464ad7ab", items: [] }]);
  });
});
