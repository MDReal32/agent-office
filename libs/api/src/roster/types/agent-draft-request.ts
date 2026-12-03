/**
 * What the superadmin asks Claude for when drafting a new agent: the room it belongs to, the department
 * it sits in there, and in their own words what it should do.
 */
export interface AgentDraftRequest {
  roomId: string;
  department: string;
  brief: string;
}
