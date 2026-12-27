import type { FeatureOverview } from "./feature-overview";
import type { IdeaOverview } from "./idea-overview";
import type { ProjectOverview } from "./project-overview";
import type { TaskOverview } from "./task-overview";

/**
 * What the office works on by itself.
 */
export interface WorkOverview {
  isPaused: boolean;
  projects: ProjectOverview[];
  features: FeatureOverview[];
  tasks: TaskOverview[];
  ideas: IdeaOverview[];
}
