import type { DeskDetails } from "@agent-office/api";

import { formatModel } from "./format-model";

/**
 * The model that answers somebody right now, or while they rest the one they begin with, and how hard they
 * think.
 */
export const describeModel = ({ model, runningModel, effort }: DeskDetails) =>
  [formatModel(runningModel ?? model ?? "the plan's usual model"), effort && `${effort} effort`]
    .filter(Boolean)
    .join(", ");
