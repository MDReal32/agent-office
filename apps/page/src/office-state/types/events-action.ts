import type { OfficeEvent } from "@agent-office/api";

export interface EventsAction {
  kind: "events";
  events: OfficeEvent[];
}
