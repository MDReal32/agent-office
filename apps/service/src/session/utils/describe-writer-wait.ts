/**
 * What a writer says when its request waits: that it will start once the office is free, and what it
 * is waiting for now.
 */
export const describeWriterWait = (reasons: string[]) =>
  `I will start once nothing else is working and the checkout is clean and pushed. Waiting for: ${reasons.join("; ")}.`;
