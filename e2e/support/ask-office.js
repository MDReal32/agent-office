import assert from "node:assert/strict";

import { COORDINATOR } from "./const.js";

/**
 * Writes what the owner says into the chat and answers what the office says to it. Only for one message at a time: the
 * office puts its answers to messages that come together into one. An office home's `coordinator` answers there.
 */
export const askOffice = async (chat, text, coordinator = COORDINATOR) => {
  const heard = chat.messages().length;
  const response = await chat.write(text);
  assert.equal(response.status, 202, `the office didn't take “${text}”`);
  const answer = await chat.waitFor(messages => messages.slice(heard).find(message => message.actorId === coordinator));

  return answer.text;
};
