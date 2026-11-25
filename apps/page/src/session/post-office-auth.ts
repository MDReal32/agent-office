import { OFFICE_API_PATH } from "../connection/const";

export const postOfficeAuth = (route: string, body: object) =>
  fetch(`${OFFICE_API_PATH}${route}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body)
  });
