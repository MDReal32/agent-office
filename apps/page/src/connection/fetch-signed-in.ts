import { SESSION_EXPIRED_MESSAGE } from "../session/const";
import type { OfficeSessionKeeper } from "../session/session-keeper";
import { SignedOutError } from "../session/signed-out-error";
import { OFFICE_API_PATH } from "./const";

/**
 * Sends a request to the office as the signed-in founder. A 401 means the session is over, since the
 * office has no refresh token, so it ends the session.
 */
export const fetchSignedIn = async (keeper: OfficeSessionKeeper, path: string, init: RequestInit = {}) => {
  const headers = new Headers(init.headers);
  headers.set("Authorization", `Bearer ${keeper.accessToken}`);
  const response = await fetch(`${OFFICE_API_PATH}${path}`, { ...init, headers });

  if (response.status === 401) {
    keeper.end(SESSION_EXPIRED_MESSAGE);
    throw new SignedOutError(SESSION_EXPIRED_MESSAGE);
  }
  return response;
};
