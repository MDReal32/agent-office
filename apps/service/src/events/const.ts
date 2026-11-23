/**
 * How many past events a page that connects late is sent first. The office keeps no history beyond
 * this until it stores its event log.
 */
export const EVENT_REPLAY_LIMIT = 2000;

export const OFFICE_EVENT = {
  occupantArrived: "occupant.arrived",
  chatMessage: "chat.message",
  workStarted: "work.started",
  workTool: "work.tool",
  workProgressed: "work.progressed",
  workFinished: "work.finished",
  permissionDenied: "permission.denied",
  turnFinished: "turn.finished",
  sessionEnded: "session.ended"
} as const;
