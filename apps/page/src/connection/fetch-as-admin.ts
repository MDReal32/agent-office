import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { OFFICE_ACCESS_DENIED_MESSAGE, SESSION_EXPIRED_MESSAGE } from "../session/const";
import { SignedOutError } from "../session/signed-out-error";
import { OFFICE_API_PATH } from "./const";

const send = (path: string, init: RequestInit, accessToken: string) => {
  const headers = new Headers(init.headers);
  headers.set("Authorization", `Bearer ${accessToken}`);
  return fetch(`${OFFICE_API_PATH}${path}`, { ...init, headers });
};

/**
 * Sends a request to the office as the signed-in admin. An expired access token is renewed once and
 * the request sent again. A token still refused after that, or roles without `office.use`, end the
 * session.
 */
export const fetchAsAdmin = async (keeper: AdminSessionKeeper, path: string, init: RequestInit = {}) => {
  const usedToken = keeper.accessToken;
  const first = await send(path, init, usedToken);
  const response =
    first.status === 401 ? await keeper.renew(usedToken).then(() => send(path, init, keeper.accessToken)) : first;

  if (response.status === 401) {
    keeper.end(SESSION_EXPIRED_MESSAGE);
    throw new SignedOutError(SESSION_EXPIRED_MESSAGE);
  }
  if (response.status === 403) {
    keeper.end(OFFICE_ACCESS_DENIED_MESSAGE);
    throw new SignedOutError(OFFICE_ACCESS_DENIED_MESSAGE);
  }
  return response;
};
