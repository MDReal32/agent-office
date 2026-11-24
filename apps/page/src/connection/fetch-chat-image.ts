import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchAsAdmin } from "./fetch-as-admin";

export const fetchChatImage = async (keeper: AdminSessionKeeper, imageId: string) => {
  const response = await fetchAsAdmin(keeper, `/images/${encodeURIComponent(imageId)}`);
  assertResponseOk(response);
  return response.blob();
};
