import type { PlanItem } from "@example-org/office-api";

import type { PlanChange } from "../types/plan-change";

const setStatus = (items: PlanItem[], status: PlanItem["status"], isChosen: (index: number) => boolean) =>
  items.map((item, index) => (isChosen(index) ? { ...item, status } : item));

/**
 * The task list after the desktop app's plan tool changes it: `items` replace the list, `advance`
 * completes the step in progress and starts the next pending one, and `done` and `start` complete or
 * start steps by position.
 */
export const applyPlanChange = (current: PlanItem[], { items, advance, done, start }: PlanChange) => {
  let next = items ? items.map(({ content, status }) => ({ content, status })) : current;

  if (advance) {
    const active = next.findIndex(({ status }) => status === "in_progress");
    const following = next.findIndex(({ status }, index) => index > active && status === "pending");
    next = setStatus(
      setStatus(next, "completed", index => index === active),
      "in_progress",
      index => index === following
    );
  }
  if (done) {
    next = setStatus(next, "completed", index => done.includes(index + 1));
  }
  if (start !== undefined) {
    next = setStatus(next, "in_progress", index => index + 1 === start);
  }

  return next;
};
