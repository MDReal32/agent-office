import type { Room } from "@example-org/office-api";

import type { RoomPlan } from "./room-plan";

export interface PlannedRoom {
  room: Room;
  plan: RoomPlan;
  occupantIds: string[];
}
