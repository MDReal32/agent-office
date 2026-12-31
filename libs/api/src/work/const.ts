export const WORK_ROUTE = "work";

/**
 * How a project's queue stands: `waiting-for-limit` until the plan has room again, `queued` for its
 * turn, an answer or a deployment, `blocked` when all it has left needs the owner.
 */
export const PROJECT_STATES = ["working", "paused", "waiting-for-limit", "queued", "blocked", "idle"] as const;

/** How far a project is made ready for the office, once, before its first task. */
export const PREPARATION_STATES = ["waiting", "running", "done", "failed"] as const;

export const FEATURE_STATES = ["queued", "active", "passed", "released", "shipped", "parked", "cancelled"] as const;

export const TASK_STATES = ["waiting", "running", "interrupted", "done", "parked", "cancelled"] as const;

export const TASK_PHASES = [
  "learn",
  "plan",
  "build",
  "review",
  "fix",
  "test-locally",
  "test-alpha",
  "test-mobile"
] as const;

export const IDEA_STATES = ["open", "approved", "rejected", "dropped"] as const;
