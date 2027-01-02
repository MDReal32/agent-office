import type { ConnectionPhase } from "./connection-phase";

export interface ConnectionStatus {
  phase: ConnectionPhase;
  detail: string | null;
}
