import type { OFFICE_EVENT } from "../const";
import type { PlanItem } from "./plan-item";

/**
 * Someone's task list as it stands now, such as a Claude Code session's plan for the founder's last
 * prompt. An empty list means there is none any more.
 */
export interface PlanUpdatedEvent {
  type: typeof OFFICE_EVENT.planUpdated;
  actorId: string;
  items: PlanItem[];
}
