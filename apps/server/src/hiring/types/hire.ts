import type { PullRequestLink, RosterAgent, RosterRoom } from "@agent-office/api";

/**
 * A new agent whose pull request is open: it waits on the floor plan until the pull request is merged
 * and its file is in the workspace. `room` is the room the pull request adds its department to, null
 * when it changes none.
 */
export interface Hire {
  agent: RosterAgent;
  room: RosterRoom | null;
  pullRequest: PullRequestLink;
}
