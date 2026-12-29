import type { RepositoryConnectionState } from "./repository-connection-state";

/**
 * A repository the coordinator found for the owner, connected to the office only once they say it is the
 * right one. `github` is its `owner/name` there, and `name` what the office is going to call it.
 */
export type RepositoryConnection = RepositoryConnectionState & {
  id: string;
  github: string;
  name: string;
  address: string;
  description: string | null;
  isPrivate: boolean;
  branch: string;
  pushedAt: string | null;
};
