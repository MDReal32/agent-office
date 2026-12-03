import type { FloorPlan, OfficeEvent } from "@agent-office/api";

import type { ConnectionStatus } from "./connection-status";

export interface ConnectionHandlers {
  onReset: (floorPlan: FloorPlan) => void;
  onEvents: (events: OfficeEvent[]) => void;
  onStatus: (status: ConnectionStatus) => void;
}
