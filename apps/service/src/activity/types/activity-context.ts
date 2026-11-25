import type { MessageImage, PlanItem } from "@example-org/office-api";

import type { Seating } from "../../floor-plan/types/seating";
import type { SaidText } from "./said-text";

/**
 * `seatAgent` seats a subagent by its type, `seatSession` a session's own desk. `handbacks` holds each
 * running subagent's report, by agent id, from its `SubagentHandback` call until it stops. `said`
 * holds what each session last said in its current turn, by its desk id, so it is said only once.
 * `plans` holds each session's task list, by session id, so a change to it can be applied. `saveImage`
 * keeps an image the founder sent with a prompt and gives its id.
 */
export interface ActivityContext {
  seatAgent: (agentName: string) => Seating;
  seatSession: (deskId: string) => Seating;
  handbacks: Map<string, string>;
  said: Map<string, SaidText>;
  plans: Map<string, PlanItem[]>;
  saveImage: (image: MessageImage) => string;
}
