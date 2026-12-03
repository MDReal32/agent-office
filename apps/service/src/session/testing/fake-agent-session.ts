import type { AgentInfo, SDKControlGetUsageResponse, SDKMessage, SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import type { AgentSession } from "../types/agent-session";
import type { StartAgentSessionParams } from "../types/start-agent-session";

/**
 * Stands in for Claude Code in tests: it lists two agents, answers each prompt with the given
 * messages, reports the plan's limits as `planUsage`, and remembers the options and prompts it was
 * given.
 */
export class FakeAgentSession implements AgentSession {
  readonly prompts: SDKUserMessage[] = [];
  options: StartAgentSessionParams["options"] | null = null;
  closed = false;
  private prompt: AsyncIterable<SDKUserMessage> | null = null;

  constructor(private readonly replies: SDKMessage[] = []) {}

  start = (params: StartAgentSessionParams) => {
    this.options = params.options;
    this.prompt = params.prompt;

    return this;
  };

  supportedAgents() {
    return Promise.resolve<AgentInfo[]>([
      { name: "ba-assistant", description: "BA" },
      { name: "Explore", description: "Search" }
    ]);
  }

  planUsage: Pick<SDKControlGetUsageResponse, "rate_limits_available" | "rate_limits"> = {
    rate_limits_available: true,
    rate_limits: {
      five_hour: { utilization: 34, resets_at: "2026-11-24T18:20:00Z" },
      seven_day: { utilization: 12, resets_at: "2026-11-30T09:00:00Z" }
    }
  };

  usage_EXPERIMENTAL_MAY_CHANGE_DO_NOT_RELY_ON_THIS_API_YET() {
    return Promise.resolve(this.planUsage);
  }

  close() {
    this.closed = true;
  }

  async *[Symbol.asyncIterator]() {
    if (!this.prompt) {
      return;
    }

    for await (const prompt of this.prompt) {
      this.prompts.push(prompt);
      yield* this.replies;
    }
  }
}
