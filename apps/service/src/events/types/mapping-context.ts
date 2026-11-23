import type { Seating } from "../../floor-plan/types/seating";
import type { TaskRegistry } from "../task-registry";

export interface MappingContext {
  tasks: TaskRegistry;
  seatAgent: (agentName: string) => Seating;
}
