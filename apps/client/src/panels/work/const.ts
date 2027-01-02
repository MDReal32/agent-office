import type { FeatureState, IdeaState, ProjectState, TaskPhase, TaskState } from "@agent-office/api";

export const WORK_OPEN_POLL_MS = 5000;

/**
 * How often the closed panel reads, only to know whether there is a project to show.
 */
export const WORK_CLOSED_POLL_MS = 60_000;

export const PROJECT_STATE_LABEL: Record<ProjectState, string> = {
  working: "Working",
  paused: "Paused",
  "waiting-for-limit": "Waiting for limit",
  queued: "Waiting",
  blocked: "Blocked",
  idle: "Idle"
};

export const PROJECT_STATE_CLASS: Record<ProjectState, string> = {
  working: "bg-green-500/15 text-green-300",
  paused: "bg-white/10 text-neutral-300",
  "waiting-for-limit": "bg-amber-500/15 text-amber-300",
  queued: "bg-sky-500/15 text-sky-300",
  blocked: "bg-red-500/15 text-red-300",
  idle: "bg-white/5 text-neutral-400"
};

export const OPEN_FEATURE_STATES: readonly FeatureState[] = ["active", "parked", "queued", "passed", "released"];

export const FEATURE_STATE_LABEL: Record<FeatureState, string> = {
  queued: "Next",
  active: "In work",
  passed: "Tested, waits for the release",
  released: "Waits for your merge",
  shipped: "Shipped",
  parked: "Needs you",
  cancelled: "Cancelled"
};

export const TASK_PHASE_LABEL: Record<TaskPhase, string> = {
  learn: "getting to know the project",
  plan: "planning",
  build: "building",
  review: "review",
  fix: "fixing",
  "test-locally": "testing",
  "test-alpha": "testing on alpha",
  "test-mobile": "testing the mobile app"
};

export const TASK_DOT_CLASS: Record<TaskState, string> = {
  waiting: "bg-neutral-500",
  running: "bg-green-500",
  interrupted: "bg-amber-400",
  done: "bg-sky-400",
  parked: "bg-red-500",
  cancelled: "bg-neutral-700"
};

export const IDEA_STATE_LABEL: Record<IdeaState, string> = {
  open: "Waits for your decision",
  approved: "Approved",
  rejected: "Turned down",
  dropped: "Dropped"
};
