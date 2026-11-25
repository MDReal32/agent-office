import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, it } from "node:test";

import { MAX_TEXT_LENGTH } from "./const.mjs";
import { isOfficeUnreachable } from "./is-office-unreachable.mjs";
import { pickActivity } from "./pick-activity.mjs";
import { pickPromptImages } from "./pick-prompt-images.mjs";
import { pickSaidText } from "./pick-said-text.mjs";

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

  it("keeps a plan tool's steps, and never the same fields of another tool", () => {
    const items = [{ content: "Stream PM's replies", status: "in_progress", session: "x" }];

    assert.deepEqual(
      pickActivity({
        ...COMMON,
        hook_event_name: "PreToolUse",
        tool_name: "mcp__ccd_turn__update_plan",
        tool_use_id: "toolu_4",
        tool_input: { items, scope: "continuation" }
      }).tool_input,
      { items }
    );
    assert.equal(
      pickActivity({
        ...COMMON,
        hook_event_name: "PreToolUse",
        tool_name: "mcp__some__tool",
        tool_use_id: "toolu_5",
        tool_input: { items: ["private"] }
      }).tool_input,
      undefined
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

const writeTranscript = entries => {
  const path = join(mkdtempSync(join(tmpdir(), "office-hook-")), "transcript.jsonl");
  writeFileSync(path, `${entries.map(entry => JSON.stringify(entry)).join("\n")}\n`);

  return path;
};

const prompt = text => ({ type: "user", message: { role: "user", content: text } });
const said = (id, content) => ({ type: "assistant", message: { id, role: "assistant", content } });
const toolResult = { type: "user", message: { role: "user", content: [{ type: "tool_result", content: "ok" }] } };

describe("pickSaidText", () => {
  it("finds what the session last said in this turn, past its tool calls, with its message id", () => {
    const transcript_path = writeTranscript([
      prompt("Fix the labels"),
      said("msg_1", [{ type: "text", text: "Looking at the labels." }]),
      said("msg_1", [{ type: "tool_use", name: "Read" }]),
      toolResult,
      said("msg_2", [{ type: "thinking", thinking: "..." }]),
      said("msg_2", [{ type: "text", text: "Found it." }]),
      said("msg_2", [{ type: "text", text: "Fixing now." }]),
      said("msg_2", [{ type: "tool_use", name: "Edit" }]),
      toolResult,
      said("msg_3", [{ type: "tool_use", name: "Bash" }]),
      { ...said("msg_4", [{ type: "text", text: "A subagent's note" }]), isSidechain: true }
    ]);

    assert.deepEqual(pickSaidText({ ...COMMON, hook_event_name: "PreToolUse", transcript_path }), {
      assistant_message_id: "msg_2",
      assistant_text: "Found it.\n\nFixing now."
    });
  });

  it("finds nothing said since the founder's prompt, nor for a subagent or another event", () => {
    const transcript_path = writeTranscript([
      said("msg_1", [{ type: "text", text: "Last turn's reply" }]),
      prompt("Next task"),
      said("msg_2", [{ type: "tool_use", name: "Read" }])
    ]);

    assert.deepEqual(pickSaidText({ ...COMMON, hook_event_name: "PreToolUse", transcript_path }), {});
    assert.deepEqual(
      pickSaidText({ ...COMMON, hook_event_name: "PreToolUse", agent_id: "agent-1", transcript_path }),
      {}
    );
    assert.deepEqual(pickSaidText({ ...COMMON, hook_event_name: "Stop", transcript_path }), {});
  });
});

const image = (media_type, data) => ({ type: "image", source: { type: "base64", media_type, data } });
const imagePrompt = (promptId, text, images) => ({
  type: "user",
  promptId,
  message: { role: "user", content: [...images, { type: "text", text }] }
});

describe("pickPromptImages", () => {
  const submitted = { ...COMMON, hook_event_name: "UserPromptSubmit", prompt_id: "prompt-2", prompt: "Look at this" };

  it("finds the images of the prompt it was given, leaving out a type the office does not keep", async () => {
    const transcript_path = writeTranscript([
      imagePrompt("prompt-1", "Earlier", [image("image/png", "b2xk")]),
      said("msg_1", [{ type: "text", text: "Done." }]),
      imagePrompt("prompt-2", "Look at this", [image("image/png", "bmV3"), image("image/bmp", "Ym1w")])
    ]);

    assert.deepEqual(await pickPromptImages({ ...submitted, transcript_path }, 0), {
      prompt_images: [{ mediaType: "image/png", data: "bmV3" }]
    });
  });

  it("matches the prompt by its text when Claude Code gives no prompt id", async () => {
    const transcript_path = writeTranscript([imagePrompt(undefined, "Look at this", [image("image/jpeg", "anBn")])]);

    assert.deepEqual(await pickPromptImages({ ...submitted, prompt_id: undefined, transcript_path }, 0), {
      prompt_images: [{ mediaType: "image/jpeg", data: "anBn" }]
    });
  });

  it("gives up on a prompt not written yet, and finds nothing for a subagent or another event", async () => {
    const transcript_path = writeTranscript([imagePrompt("prompt-1", "Earlier", [image("image/png", "b2xk")])]);

    assert.deepEqual(await pickPromptImages({ ...submitted, transcript_path }, 0), {});
    assert.deepEqual(await pickPromptImages({ ...submitted, agent_id: "agent-1", transcript_path }, 0), {});
    assert.deepEqual(await pickPromptImages({ ...COMMON, hook_event_name: "PreToolUse", transcript_path }, 0), {});
  });
});
