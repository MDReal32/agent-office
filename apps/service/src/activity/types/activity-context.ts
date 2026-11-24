import type { Seating } from "../../floor-plan/types/seating";

/**
 * `seatAgent` seats a subagent by its type, `seatSession` a session's own desk. `handbacks` holds each
 * running subagent's report, by agent id, from its `SubagentHandback` call until it stops.
 */
export interface ActivityContext {
  seatAgent: (agentName: string) => Seating;
  seatSession: (deskId: string) => Seating;
  handbacks: Map<string, string>;
}
