import type { Seating } from "../../floor-plan/types/seating";

/**
 * `handbacks` holds each running subagent's report, by agent id, from its `SubagentHandback` call
 * until it stops.
 */
export interface ActivityContext {
  seatAgent: (agentName: string) => Seating;
  handbacks: Map<string, string>;
}
