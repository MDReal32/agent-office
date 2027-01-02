import type { Coordination } from "./coordination";
import type { Person } from "./person";
import type { PullRequestLink } from "./pull-request-link";

/**
 * `department` is the department an agent's file names, null for a person and for an agent that
 * belongs to none. It differs from `roomId`, since a room holds departments. `person` is the person an
 * agent is played as, from its agent file, null for anyone without one. `hiring` is the pull request
 * that adds a new agent, set only while the agent waits for it to be merged and pulled. `coordination` is
 * set for a coordinator alone. `repository` is the repository of a home an agent belongs to, whose name its id
 * starts with, as in `shop:reviewer`.
 */
export interface Occupant {
  id: string;
  kind: "agent" | "person";
  roomId: string;
  department: string | null;
  person: Person | null;
  hiring?: PullRequestLink;
  coordination?: Coordination;
  repository?: string;
}
