import type { DeskState } from "./types/desk-state";
import type { DeskStatus } from "./types/desk-status";

/**
 * Ends one piece of the office's own work by its id, or without a known one whatever else goes on at the desk. The desk
 * takes the status only once nothing is left there.
 */
export const finishDeskWork = (desk: DeskState, status: DeskStatus, taskId?: string): DeskState => {
  const officeWork = new Map(desk.officeWork);
  const isAtSomethingElse = taskId !== undefined && officeWork.delete(taskId) && desk.isAtSomethingElse;
  const isWorking = officeWork.size > 0 || isAtSomethingElse;

  return {
    ...desk,
    officeWork,
    isAtSomethingElse,
    status: isWorking ? "working" : status,
    assignment: [...officeWork.values()].at(-1) ?? desk.assignment,
    tool: null
  };
};
