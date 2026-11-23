import type { AgentInfo, SDKMessage } from "@anthropic-ai/claude-agent-sdk";

/**
 * The part of the SDK's `Query` the office uses, so tests can stand in for it without starting
 * Claude Code.
 */
export interface AgentSession extends AsyncIterable<SDKMessage> {
  supportedAgents(): Promise<AgentInfo[]>;
  close(): void;
}
