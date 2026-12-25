import type { AgentDraft, RosterAgent, RosterRoom } from "@agent-office/api";

import { findRoomOfDepartment } from "./find-room-of-department";

/**
 * A template as a new agent's draft: in the room that holds its department, or else in a new one named
 * after it.
 */
export const toTemplateDraft = (template: RosterAgent, rooms: RosterRoom[]): AgentDraft => ({
  roomId: template.department && (findRoomOfDepartment(rooms, template.department)?.id ?? template.department),
  agent: template
});
