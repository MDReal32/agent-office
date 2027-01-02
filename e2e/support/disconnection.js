import assert from "node:assert/strict";
import { setTimeout as wait } from "node:timers/promises";

import { ANSWER_LIMIT_MS, OFFICE_API, POLL_MS } from "./const.js";

const call = ({ url, accessToken }, path, method = "GET") =>
  fetch(`${url}${OFFICE_API}${path}`, { method, headers: { Authorization: `Bearer ${accessToken}` } });

/** What the office page's window shows of the repository the office asks about, or null while it asks nothing. */
export const readDisconnection = async office => {
  const response = await call(office, "/disconnection");
  assert.equal(response.status, 200, "the office didn't say what it asks about");

  return (await response.json()).disconnection;
};

/** Waits until what the window shows passes `check`, and answers it. */
export const waitForDisconnection = async (office, check, limit = ANSWER_LIMIT_MS) => {
  const deadline = Date.now() + limit;
  let shown = await readDisconnection(office);
  while (!check(shown)) {
    if (Date.now() > deadline) {
      throw new Error(`The window didn't come to that within ${limit} ms. It shows ${JSON.stringify(shown)}.`);
    }
    await wait(POLL_MS);
    shown = await readDisconnection(office);
  }

  return shown;
};

/** Says yes in the window the way its button does, also to try a failed disconnect again. */
export const acceptDisconnection = (office, id) => call(office, `/disconnection/${id}/accept`, "POST");

/** Says no in the window the way its button, Escape and closing it do. */
export const declineDisconnection = (office, id) => call(office, `/disconnection/${id}`, "DELETE");
