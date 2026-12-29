/**
 * What the empty field says: who it writes to, the coordinator with the agents a `@` reaches, or the agent
 * whose conversation is open. `repository` is set in the chat of one of a home's repositories'
 * coordinators, where the office's coordinator is the one who answers.
 */
export const composerPlaceholder = (addressee: string | null, coordinator: string, repository: string | null) => {
  if (repository !== null) {
    return `Write to ${coordinator} about ${repository}…`;
  }

  return addressee === null ? `Write to ${coordinator}, or @ an agent…` : `Write to ${addressee}…`;
};
