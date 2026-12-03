import type { Options, SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import type { AgentSession } from "./agent-session";

export interface StartAgentSessionParams {
  prompt: AsyncIterable<SDKUserMessage>;
  options: Options;
}

export type StartAgentSession = (params: StartAgentSessionParams) => AgentSession;
