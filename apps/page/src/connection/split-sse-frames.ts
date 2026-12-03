/**
 * Splits buffered server-sent-event text into the complete frames it holds and the unfinished rest,
 * which the caller keeps and prepends to the next chunk.
 */
export const splitSseFrames = (buffer: string) => {
  const parts = buffer.replaceAll("\r\n", "\n").split("\n\n");
  return { frames: parts.slice(0, -1), rest: parts.at(-1) ?? "" };
};
