import type { ProjectPreparation } from "./project-preparation";
import type { ProjectState } from "./project-state";

/**
 * One project the office works on. `usageShare` is its part of what the office's own work used in the
 * last seven days, in percent, or null when there was none.
 */
export interface ProjectOverview {
  name: string;
  state: ProjectState;
  isFirst: boolean;
  usageShare: number | null;
  preparation: ProjectPreparation;
}
