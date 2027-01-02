export const OFFICE_EVENT = {
  occupantArrived: "occupant.arrived",
  occupantLeft: "occupant.left",
  floorPlanChanged: "floor-plan.changed",
  agentProposed: "roster.agent-proposed",
  briefChanged: "brief.changed",
  connectionChanged: "connection.changed",
  disconnectionChanged: "disconnection.changed",
  presenceChanged: "presence.changed",
  chatMessage: "chat.message",
  chatRestored: "chat.restored",
  chatDelta: "chat.delta",
  workStarted: "work.started",
  workTool: "work.tool",
  workProgressed: "work.progressed",
  workFinished: "work.finished",
  permissionDenied: "permission.denied",
  turnFinished: "turn.finished",
  sessionEnded: "session.ended",
  planUpdated: "plan.updated"
} as const;

export const PLAN_ITEM_STATUS = ["pending", "in_progress", "completed"] as const;

/**
 * What the id of the office's own work begins with. Its end always comes with the id it began with, so it stays open
 * while something else, such as a turn in the chat, ends at the same desk.
 */
export const OFFICE_WORK_PREFIX = "work-";
