import type { SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

export const toUserMessage = (text: string) =>
  ({
    type: "user",
    message: { role: "user", content: text },
    parent_tool_use_id: null
  }) satisfies SDKUserMessage;
