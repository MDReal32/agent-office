import type { AgentChanges, RosterAgent } from "@agent-office/api";

export const toAgentChanges = ({ id: _id, ...changes }: RosterAgent) => changes satisfies AgentChanges;
