import type { MessageImage, SendMessageResponse } from "@example-org/office-api";

import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchAsAdmin } from "./fetch-as-admin";

/**
 * Sends the founder's message to PM, `conversationId` null, or to the agent whose conversation it is,
 * and answers with where the office handed it, since a message to PM that addresses an agent with
 * `@<agent>` goes to that agent's conversation.
 */
export const postOfficeMessage = async (
  keeper: AdminSessionKeeper,
  text: string,
  images: MessageImage[],
  conversationId: string | null
) => {
  const response = await fetchAsAdmin(keeper, "/messages", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ text, images, conversationId })
  });
  assertResponseOk(response);
  const sent: SendMessageResponse = await response.json();
  return sent;
};
