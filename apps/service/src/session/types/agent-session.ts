import type { AgentInfo, SDKControlGetUsageResponse, SDKMessage } from "@anthropic-ai/claude-agent-sdk";

/**
 * The part of the SDK's `Query` the office uses, so tests can stand in for it without starting
 * Claude Code. The usage method is the SDK's experimental one, read only for the plan's limits.
 */
export interface AgentSession extends AsyncIterable<SDKMessage> {
  supportedAgents(): Promise<AgentInfo[]>;
  usage_EXPERIMENTAL_MAY_CHANGE_DO_NOT_RELY_ON_THIS_API_YET(options?: {
    skipBehaviors?: boolean;
  }): Promise<Pick<SDKControlGetUsageResponse, "rate_limits_available" | "rate_limits">>;
  close(): void;
}
