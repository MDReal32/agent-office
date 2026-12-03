import type { SDKTaskProgressMessage } from "@anthropic-ai/claude-agent-sdk";
import type { WorkUsage } from "@example-org/office-api";

export const toWorkUsage = (usage: SDKTaskProgressMessage["usage"]) =>
  ({
    totalTokens: usage.total_tokens,
    toolUses: usage.tool_uses,
    durationMs: usage.duration_ms
  }) satisfies WorkUsage;
