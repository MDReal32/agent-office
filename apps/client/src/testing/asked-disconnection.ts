import type { RepositoryDisconnection } from "@agent-office/api";

/** A request to take a repository out, as the office answers it before the owner has said yes or no. */
export const ASKED_DISCONNECTION: RepositoryDisconnection = {
  id: "request-1",
  name: "blog",
  github: "example-org/blog",
  address: "https://github.com/example-org/blog",
  unfinishedFeatures: 2,
  runningAgents: 3,
  folder: "/home/owner/office/.state/disconnected/blog",
  state: "asked"
};
