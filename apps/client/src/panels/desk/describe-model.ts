import type { DeskDetails } from "@agent-office/api";

/**
 * The model somebody thinks with, the one that takes over when it is unavailable, and how hard they think.
 */
export const describeModel = ({ model, backupModel, effort }: DeskDetails) =>
  [model ?? "the plan's usual model", backupModel && `then ${backupModel}`, effort && `${effort} effort`]
    .filter(Boolean)
    .join(", ");
