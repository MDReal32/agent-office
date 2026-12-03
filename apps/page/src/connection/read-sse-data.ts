const DATA_FIELD = "data:";

/**
 * Returns a frame's `data` lines joined by newlines, as the server-sent-events format defines, or null
 * for a frame without data, such as a comment or a keep-alive.
 */
export const readSseData = (frame: string) => {
  const lines = frame
    .split("\n")
    .filter(line => line.startsWith(DATA_FIELD))
    .map(line => line.slice(DATA_FIELD.length))
    .map(value => (value.startsWith(" ") ? value.slice(1) : value));
  return lines.length === 0 ? null : lines.join("\n");
};
