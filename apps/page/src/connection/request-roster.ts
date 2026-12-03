import { ROSTER_ROUTE } from "@agent-office/api";

import type { OfficeSessionKeeper } from "../session/session-keeper";
import { fetchSignedIn } from "./fetch-signed-in";
import type { OfficeErrorBody } from "./types/office-error-body";

/**
 * Sends a request to the office's rooms and agents, and rejects with the office's own reason when it
 * refuses, so the form that sent it can say why.
 */
export const requestRoster = async (keeper: OfficeSessionKeeper, path: string, method = "GET", body?: unknown) => {
  const response = await fetchSignedIn(keeper, `/${ROSTER_ROUTE}${path}`, {
    method,
    headers: body === undefined ? undefined : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body)
  });
  if (!response.ok) {
    const { message }: OfficeErrorBody = await response.json();
    throw new Error(message);
  }

  return response;
};
