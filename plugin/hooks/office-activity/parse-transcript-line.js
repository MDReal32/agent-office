/**
 * One transcript entry, or null for a line that is not JSON, such as the last one while Claude Code
 * is still writing it, which the next hook call reads whole.
 */
export const parseTranscriptLine = line => {
  if (!line.trim()) {
    return null;
  }

  try {
    return JSON.parse(line);
  } catch (error) {
    if (error instanceof SyntaxError) {
      return null;
    }
    throw error;
  }
};
