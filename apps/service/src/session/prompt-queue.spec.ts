import { describe, expect, it } from "vitest";

import { PromptQueueClosedError } from "./errors/prompt-queue-closed.error";
import { PromptQueue } from "./prompt-queue";
import { toUserMessage } from "./utils/to-user-message";

const collect = async (queue: PromptQueue) => {
  const texts: unknown[] = [];
  for await (const message of queue) {
    texts.push(message.message.content);
  }

  return texts;
};

describe("PromptQueue", () => {
  it("yields messages pushed before and after the reader starts waiting, in order", async () => {
    const queue = new PromptQueue();
    queue.push(toUserMessage("first"));
    const reading = collect(queue);

    await Promise.resolve();
    queue.push(toUserMessage("second"));
    queue.close();

    expect(await reading).toEqual(["first", "second"]);
  });

  it("refuses a message after it is closed", () => {
    const queue = new PromptQueue();
    queue.close();

    expect(() => queue.push(toUserMessage("late"))).toThrow(PromptQueueClosedError);
  });
});
