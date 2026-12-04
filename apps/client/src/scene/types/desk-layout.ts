import type { Seat } from "./seat";

export interface DeskLayout extends Seat {
  occupantId: string;
}
