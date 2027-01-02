import { setTimeout as wait } from "node:timers/promises";

import { ANSWER_LIMIT_MS, OFFICE_API, POLL_MS } from "./const.js";

/**
 * Sits at the owner's desk the way the office page does: it reads the office's events as they come and writes into the
 * chat. `events` holds every event since it sat down, `messages()` the chat messages among them, in their order.
 */
export const openChat = async ({ url, accessToken }) => {
  const leaving = new AbortController();
  const headers = { Authorization: `Bearer ${accessToken}` };
  const stream = await fetch(`${url}${OFFICE_API}/events`, { headers, signal: leaving.signal });
  if (!stream.ok) {
    throw new Error(`The office answered ${stream.status} to its events.`);
  }
  const events = [];
  let failure = null;

  const read = async () => {
    const decoder = new TextDecoder();
    let unread = "";
    for await (const piece of stream.body) {
      const blocks = (unread + decoder.decode(piece, { stream: true })).split("\n\n");
      unread = blocks.pop();
      for (const block of blocks) {
        const lines = block.split("\n");
        const data = lines.filter(line => line.startsWith("data:")).map(line => line.slice("data:".length).trim());
        if (lines.some(line => line.startsWith("event:")) || data.join("") === "") {
          continue;
        }
        events.push(JSON.parse(data.join("\n")));
      }
    }
  };
  read().catch(error => {
    if (!leaving.signal.aborted) {
      failure = error;
    }
  });

  const messages = () => events.filter(event => event.type === "chat.message");

  /** Looks once more after the limit, so that what came while this machine stalled past it still counts. */
  const waitFor = async (find, limit = ANSWER_LIMIT_MS) => {
    const deadline = Date.now() + limit;
    for (;;) {
      if (failure) {
        throw failure;
      }
      const found = find(messages());
      if (found) {
        return found;
      }
      if (Date.now() >= deadline) {
        break;
      }
      await wait(POLL_MS);
    }
    const said = messages().map(message => `${message.actorId}: ${message.text}`);

    throw new Error(`Nothing of that came within ${limit} ms. The chat so far:\n${said.join("\n")}`);
  };

  const write = (text, conversationId) =>
    fetch(`${url}${OFFICE_API}/messages`, {
      method: "POST",
      headers: { ...headers, "Content-Type": "application/json" },
      body: JSON.stringify({ text, ...(conversationId ? { conversationId } : {}) })
    });

  await waitFor(() => events.some(event => event.type === "floor-plan.changed"));

  return {
    events,
    messages,
    waitFor,
    write,
    leave: () => leaving.abort()
  };
};
