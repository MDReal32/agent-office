import type { OfficeEvent } from "@example-org/office-api";

import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { STREAM_SILENCE_LIMIT_MS } from "./const";
import { fetchAsAdmin } from "./fetch-as-admin";
import { parseOfficeEvents } from "./parse-office-events";
import { readWithin } from "./read-within";
import { splitSseFrames } from "./split-sse-frames";

/**
 * Reads `/events` with `fetch` because a browser's `EventSource` cannot send the `Authorization`
 * header. Resolves when the service closes the stream, and fails when it goes silent for longer than
 * its heartbeats allow, so the page connects again instead of staying on a dead stream.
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
  try {
    for (
      let chunk = await readWithin(reader, STREAM_SILENCE_LIMIT_MS);
      !chunk.done;
      chunk = await readWithin(reader, STREAM_SILENCE_LIMIT_MS)
    ) {
      const { frames, rest } = splitSseFrames(buffer + chunk.value);
      buffer = rest;
      const events = parseOfficeEvents(frames);
      if (events.length > 0) {
        onEvents(events);
      }
    }
  } catch (error) {
    await reader.cancel();
    throw error;
  }
};
