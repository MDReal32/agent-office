import type { AgentInfo, SDKMessage, SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import type { AgentSession } from "../types/agent-session";
import type { StartAgentSessionParams } from "../types/start-agent-session";

/**
 * Stands in for Claude Code in tests: it lists two agents, answers each prompt with the given
 * messages, and remembers the options and prompts it was given.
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
