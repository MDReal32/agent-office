import type { Person } from "@agent-office/api";

/**
 * An agent the workspace defines, with the department that gives it its desk and the person it is
 * played as, both null when its file names none.
 */
export interface WorkspaceAgent {
  id: string;
  department: string | null;
  person: Person | null;
}
