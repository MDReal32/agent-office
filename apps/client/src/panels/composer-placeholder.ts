/**
 * What the empty field says: who it writes to, PM with the agents a `@` reaches, or the agent whose
 * conversation is open, and that PM can't be written to once its session has ended.
 */
export const composerPlaceholder = (addressee: string | null, closed: boolean) => {
  if (closed) {
    return "PM's session has ended. Open the chat to read.";
  }

  return addressee === null ? "Write to PM, or @ an agent…" : `Write to ${addressee}…`;
};
