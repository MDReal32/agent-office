import type { OfficeEvent } from "@example-org/office-api";

import { hasSseEventName } from "./has-sse-event-name";
import { readSseData } from "./read-sse-data";

export const parseOfficeEvents = (frames: string[]) =>
  frames.flatMap(frame => {
    const data = readSseData(frame);
    if (data === null || hasSseEventName(frame)) {
      return [];
    }

    const event: OfficeEvent = JSON.parse(data);
    return [event];
  });
