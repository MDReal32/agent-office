import type { SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";

import { PromptQueueClosedError } from "./errors/prompt-queue-closed.error";

/**
 * The session's streaming input: it stays open between messages, so the PM session lives as long as
 * the office does and keeps its conversation.
 */
export class PromptQueue implements AsyncIterable<SDKUserMessage> {
  private readonly waiting: SDKUserMessage[] = [];
  private wake: (() => void) | null = null;
  private closed = false;

  push(message: SDKUserMessage) {
    if (this.closed) {
      throw new PromptQueueClosedError();
    }

    this.waiting.push(message);
    this.wake?.();
  }

  close() {
    this.closed = true;
    this.wake?.();
  }

  async *[Symbol.asyncIterator]() {
    while (true) {
      const next = this.waiting.shift();
      if (next) {
        yield next;
        continue;
      }

      if (this.closed) {
        return;
      }

      await new Promise<void>(resolve => {
        this.wake = resolve;
      });
      this.wake = null;
    }
  }
}
