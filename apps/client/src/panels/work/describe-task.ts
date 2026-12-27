import type { TaskOverview } from "@agent-office/api";

import { TASK_PHASE_LABEL } from "./const";

/**
 * Where a task stands, in a few words.
 */
export const describeTask = ({ state, phase }: TaskOverview) => {
  const step = TASK_PHASE_LABEL[phase];

  switch (state) {
    case "running":
      return step;
    case "waiting":
      return `next: ${step}`;
    case "interrupted":
      return `goes on with ${step}`;
    case "parked":
      return `stuck at ${step}`;
    default:
      return state;
  }
};
