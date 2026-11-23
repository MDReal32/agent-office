import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchAsAdmin } from "./fetch-as-admin";

export const postOfficeMessage = async (keeper: AdminSessionKeeper, text: string) => {
  const response = await fetchAsAdmin(keeper, "/messages", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ text })
  });
  assertResponseOk(response);
};
