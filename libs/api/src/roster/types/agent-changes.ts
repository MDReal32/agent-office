import type { RosterAgent } from "./roster-agent";

export type AgentChanges = Omit<RosterAgent, "id">;
