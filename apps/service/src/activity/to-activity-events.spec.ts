import type { Occupant } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { toActivityEvents } from "./to-activity-events";
import type { ActivityContext } from "./types/activity-context";

const SESSION_ID = "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e";

const createContext = (seatedIds: string[]) => {
  const seated = new Set(seatedIds);
  const context: ActivityContext = {
    handbacks: new Map(),
    seatAgent: agentName => {
      const occupant: Occupant = { id: agentName, kind: "agent", roomId: "lobby", department: null, person: null };
      const arrived = !seated.has(agentName);
      seated.add(agentName);

      return { occupant, arrived };
    }
  };

  return context;
};

describe("toActivityEvents", () => {
  it("seats a new session at its own lobby desk and sets it to work on the prompt", () => {
    const events = toActivityEvents(
      { hook_event_name: "UserPromptSubmit", session_id: SESSION_ID, prompt_id: "prompt-1", prompt: "Fix the labels" },
      createContext([])
    );

    expect(events).toEqual([
      { type: "occupant.arrived", occupant: expect.objectContaining({ id: "session-464ad7ab", roomId: "lobby" }) },
      { type: "work.started", actorId: "session-464ad7ab", taskId: "prompt-1", assignment: "Fix the labels" }
    ]);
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

  it("ends a session's turn at its desk with its closing text, or failed when the API stopped it", () => {
    const context = createContext(["session-464ad7ab"]);

    expect(
      toActivityEvents(
        { hook_event_name: "Stop", session_id: SESSION_ID, last_assistant_message: "Labels fit now." },
        context
      )
    ).toEqual([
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
});
