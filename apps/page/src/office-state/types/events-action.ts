import type { OfficeEvent } from "@example-org/office-api";

export interface EventsAction {
  kind: "events";
  events: OfficeEvent[];
}
