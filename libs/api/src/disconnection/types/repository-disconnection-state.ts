/**
 * How far the repository the owner asked to take out has come: their yes is awaited, its agents save their
 * work and stop, which the owner can still call off, it is being disconnected, or that failed and everything
 * was put back.
 */
export type RepositoryDisconnectionState =
  | { state: "asked" }
  | { state: "stopping" }
  | { state: "disconnecting" }
  | { state: "failed"; problem: string };
