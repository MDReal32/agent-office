import type { Seating } from "../../floor-plan/types/seating";
import type { TaskRegistry } from "../task-registry";
import type { SessionLead } from "./session-lead";

export interface MappingContext {
  lead: SessionLead;
  tasks: TaskRegistry;
  seatAgent: (agentName: string) => Seating;
}
