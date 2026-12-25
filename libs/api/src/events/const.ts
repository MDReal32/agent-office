export const OFFICE_EVENT = {
  occupantArrived: "occupant.arrived",
  occupantLeft: "occupant.left",
  floorPlanChanged: "floor-plan.changed",
  agentProposed: "roster.agent-proposed",
  briefChanged: "brief.changed",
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
