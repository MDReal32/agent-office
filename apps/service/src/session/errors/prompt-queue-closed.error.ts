export class PromptQueueClosedError extends Error {
  constructor() {
    super("the PM session has ended, so it takes no more messages");
    this.name = "PromptQueueClosedError";
  }
}
