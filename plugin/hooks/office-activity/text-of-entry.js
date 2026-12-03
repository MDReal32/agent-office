/**
 * The text an assistant entry of a transcript holds, its text blocks joined, or an empty string.
 */
export const textOfEntry = entry => {
  const content = entry.message?.content;
  if (!Array.isArray(content)) {
    return "";
  }

  return content
    .filter(block => block.type === "text" && block.text?.trim())
    .map(block => block.text)
    .join("\n\n");
};
