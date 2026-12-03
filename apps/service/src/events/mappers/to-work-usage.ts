import type { WorkUsage } from "@agent-office/api";
import type { SDKTaskProgressMessage } from "@anthropic-ai/claude-agent-sdk";

export const toWorkUsage = (usage: SDKTaskProgressMessage["usage"]) =>
  ({
    totalTokens: usage.total_tokens,
    toolUses: usage.tool_uses,
    durationMs: usage.duration_ms
  }) satisfies WorkUsage;
