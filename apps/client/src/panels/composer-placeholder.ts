/**
 * What the empty field says: who it writes to, PM with the agents a `@` reaches, or the agent whose
 * conversation is open.
 */
export const composerPlaceholder = (addressee: string | null) =>
  addressee === null ? "Write to PM, or @ an agent…" : `Write to ${addressee}…`;
