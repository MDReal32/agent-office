import type { RepositoryDisconnectionState } from "./repository-disconnection-state";

/**
 * A repository the owner named to take out of the office, which leaves only once they say yes on the page.
 * `github` is its `owner/name` there. `runningAgents` is how many of its agents are at work, which goes down
 * while they save and stop. `folder` is where its folder is kept afterwards.
 */
export type RepositoryDisconnection = RepositoryDisconnectionState & {
  id: string;
  name: string;
  github: string;
  address: string;
  unfinishedFeatures: number;
  runningAgents: number;
  folder: string;
};
