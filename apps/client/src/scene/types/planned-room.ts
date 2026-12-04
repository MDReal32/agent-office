import type { Room } from "@agent-office/api";

import type { RoomPlan } from "./room-plan";

export interface PlannedRoom {
  room: Room;
  plan: RoomPlan;
  occupantIds: string[];
}
