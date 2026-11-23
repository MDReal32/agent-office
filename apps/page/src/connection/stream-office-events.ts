import type { OfficeEvent } from "@example-org/office-api";

import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchAsAdmin } from "./fetch-as-admin";
import { parseOfficeEvents } from "./parse-office-events";
import { splitSseFrames } from "./split-sse-frames";

/**
 * Reads `/events` with `fetch` because a browser's `EventSource` cannot send the `Authorization`
 * header. Resolves when the service closes the stream.
 */
export const streamOfficeEvents = async (
  keeper: AdminSessionKeeper,
  signal: AbortSignal,
  onEvents: (events: OfficeEvent[]) => void
) => {
  const response = await fetchAsAdmin(keeper, "/events", {
    headers: { Accept: "text/event-stream" },
    signal
  });
  assertResponseOk(response);
  if (!response.body) {
    throw new Error("The office answered /events without a body.");
  }

  const reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
  let buffer = "";
  for (let chunk = await reader.read(); !chunk.done; chunk = await reader.read()) {
    const { frames, rest } = splitSseFrames(buffer + chunk.value);
    buffer = rest;
    const events = parseOfficeEvents(frames);
    if (events.length > 0) {
      onEvents(events);
    }
  }
};
