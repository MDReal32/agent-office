import type { Occupant } from "../../floor-plan/types/occupant";
import type { OFFICE_EVENT } from "../const";

export interface OccupantArrivedEvent {
  type: typeof OFFICE_EVENT.occupantArrived;
  occupant: Occupant;
}
