import { MAX_TEXT_LENGTH } from "./const.mjs";

export const cutText = value => (typeof value === "string" ? value.slice(0, MAX_TEXT_LENGTH) : value);
