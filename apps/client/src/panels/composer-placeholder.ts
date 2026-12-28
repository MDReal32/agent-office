/**
 * What the empty field says: who it writes to, the coordinator with the agents a `@` reaches, or the agent whose
 * conversation is open.
 */
export const composerPlaceholder = (addressee: string | null, coordinator: string) =>
  addressee === null ? `Write to ${coordinator}, or @ an agent…` : `Write to ${addressee}…`;
