import type { TaskPhase } from "./task-phase";
import type { TaskState } from "./task-state";

export interface TaskOverview {
  id: number;
  featureId: number;
  project: string;
  title: string;
  phase: TaskPhase;
  state: TaskState;
  /** Why it is parked. */
  reason: string | null;
  pullRequestUrl: string | null;
}
