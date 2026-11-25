import type { OfficeSessionKeeper } from "../session/session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchSignedIn } from "./fetch-signed-in";

export const fetchChatImage = async (keeper: OfficeSessionKeeper, imageId: string) => {
  const response = await fetchSignedIn(keeper, `/images/${encodeURIComponent(imageId)}`);
  assertResponseOk(response);
  return response.blob();
};
