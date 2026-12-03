/**
 * The text of a prompt's transcript entry: its content when that is a string, otherwise its text
 * blocks joined.
 */
export const promptTextOfEntry = entry => {
  const content = entry.message?.content;
  if (typeof content === "string") {
    return content;
  }

  return Array.isArray(content)
    ? content
        .filter(block => block.type === "text")
        .map(block => block.text)
        .join("\n\n")
    : "";
};
