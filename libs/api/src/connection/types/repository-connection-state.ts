/**
 * How far the repository the owner is asked about has come: their yes is awaited, it is being connected,
 * or that failed and nothing was changed.
 */
export type RepositoryConnectionState =
  | { state: "asked" }
  | { state: "connecting" }
  | { state: "failed"; problem: string };
