/**
 * A line of a JSON Lines file, or undefined when the line isn't JSON, such as one a crash cut short.
 */
export const parseJsonLine = (line: string): unknown => {
  try {
    return JSON.parse(line);
  } catch (error) {
    if (error instanceof SyntaxError) {
      return undefined;
    }
    throw error;
  }
};
