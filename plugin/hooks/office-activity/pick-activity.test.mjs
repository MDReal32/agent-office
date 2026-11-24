import assert from "node:assert/strict";
import { describe, it } from "node:test";

import { MAX_TEXT_LENGTH } from "./const.mjs";
import { isOfficeUnreachable } from "./is-office-unreachable.mjs";
import { pickActivity } from "./pick-activity.mjs";

const COMMON = {
  session_id: "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e",
  transcript_path: "/Users/someone/.claude/projects/repo/464ad7ab.jsonl",
  cwd: "/Users/someone/repo",
  permission_mode: "default"
};

describe("pickActivity", () => {
  it("keeps a tool's name but none of its input, such as a file being written", () => {
    const activity = pickActivity({
      ...COMMON,
      hook_event_name: "PreToolUse",
      tool_name: "Write",
      tool_use_id: "toolu_1",
      tool_input: { file_path: "/Users/someone/repo/.env", content: "SECRET=1" }
    });

    assert.deepEqual(activity, {
      hook_event_name: "PreToolUse",
      session_id: COMMON.session_id,
      tool_name: "Write",
      tool_use_id: "toolu_1"
    });
  });

  it("keeps the subagent and prompt of an Agent call, and a subagent's handback", () => {
    assert.deepEqual(
      pickActivity({
        ...COMMON,
        hook_event_name: "PreToolUse",
        tool_name: "Agent",
        tool_use_id: "toolu_2",
        tool_input: { subagent_type: "Explore", prompt: "Find the hooks", model: "haiku" }
      }).tool_input,
      { subagent_type: "Explore", prompt: "Find the hooks" }
    );
    assert.deepEqual(
      pickActivity({
        ...COMMON,
        hook_event_name: "PreToolUse",
        agent_id: "agent-1",
        agent_type: "Explore",
        tool_name: "SubagentHandback",
        tool_use_id: "toolu_3",
        tool_input: { message: "Found them" }
      }),
      {
        hook_event_name: "PreToolUse",
        session_id: COMMON.session_id,
        agent_id: "agent-1",
        agent_type: "Explore",
        tool_name: "SubagentHandback",
        tool_use_id: "toolu_3",
        tool_input: { message: "Found them" }
      }
    );
  });

  it("cuts a long closing text to what the office accepts", () => {
    const activity = pickActivity({
      ...COMMON,
      hook_event_name: "Stop",
      last_assistant_message: "a".repeat(MAX_TEXT_LENGTH + 10)
    });

    assert.equal(activity.last_assistant_message.length, MAX_TEXT_LENGTH);
  });
});

describe("isOfficeUnreachable", () => {
  it("is true only when the office is not running or too slow", () => {
    const refused = new TypeError("fetch failed", { cause: { code: "ECONNREFUSED" } });

    assert.equal(isOfficeUnreachable(refused), true);
    assert.equal(isOfficeUnreachable(new DOMException("timed out", "TimeoutError")), true);
    assert.equal(isOfficeUnreachable(new TypeError("fetch failed", { cause: { code: "ENOTFOUND" } })), false);
    assert.equal(isOfficeUnreachable(new SyntaxError("Unexpected token")), false);
  });
});
