import type { OfficeEvent } from "@example-org/office-api";
import type { MessageEvent } from "@nestjs/common";
import { interval, map, merge, type Observable } from "rxjs";

import { HEARTBEAT_EVENT, STREAM_HEARTBEAT_MS } from "../const";

/**
 * The office events as server-sent events, each as an unnamed event whose data is the office event,
 * with a named `heartbeat` event between them every `STREAM_HEARTBEAT_MS`.
 */
export const toEventStream = (events: Observable<OfficeEvent>) =>
  merge(
    events.pipe(map(event => ({ data: event }) satisfies MessageEvent)),
    interval(STREAM_HEARTBEAT_MS).pipe(map(() => ({ type: HEARTBEAT_EVENT, data: "" }) satisfies MessageEvent))
  );
