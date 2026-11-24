import { cutText } from "./cut-text.mjs";

/**
 * The named fields of `source` that are set, with long texts cut.
 */
export const pickFields = (source, fields) =>
  Object.fromEntries(fields.filter(field => source[field] !== undefined).map(field => [field, cutText(source[field])]));
