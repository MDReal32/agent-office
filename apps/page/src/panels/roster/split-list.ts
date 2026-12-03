/**
 * The names in a comma-separated field, without blanks.
 */
export const splitList = (text: string) =>
  text
    .split(",")
    .map(name => name.trim())
    .filter(name => name !== "");
