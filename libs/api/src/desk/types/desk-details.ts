import type { AgentEffort } from "../../roster/types/agent-effort";
import type { FeatureOverview } from "../../work/types/feature-overview";

/**
 * Who sits at a desk, each part null where the office doesn't know it. `tools` are the only ones they may
 * use, empty for all of them. `since` is when they last began or ended their work, an ISO 8601 time, null when that was before
 * the office opened. `features` is what isn't over yet of what a coordinator coordinates.
 */
export interface DeskDetails {
  about: string | null;
  model: string | null;
  backupModel: string | null;
  effort: AgentEffort | null;
  tools: string[] | null;
  since: string | null;
  features: FeatureOverview[] | null;
}
