import { once } from "node:events";
import { setTimeout } from "node:timers/promises";

import { STOP_LIMIT_MS } from "./const.js";

/** Ends the office's process as Ctrl+C would, and by force when it doesn't end by itself. */
export const stopOffice = async office => {
  if (office.exitCode !== null || office.signalCode !== null) {
    return;
  }
  const ended = once(office, "exit");
  office.kill("SIGTERM");
  const limit = new AbortController();
  const hasEnded = await Promise.race([
    ended.then(() => true),
    setTimeout(STOP_LIMIT_MS, false, { signal: limit.signal })
  ]);
  limit.abort();
  if (!hasEnded) {
    office.kill("SIGKILL");
    await ended;
  }
};
