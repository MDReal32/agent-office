import type { SDKResultMessage } from "@anthropic-ai/claude-agent-sdk";

export type TurnResult = Pick<SDKResultMessage, "total_cost_usd" | "is_error">;
