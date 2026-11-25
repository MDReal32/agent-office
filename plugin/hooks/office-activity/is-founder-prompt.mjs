/**
 * Whether a transcript entry is a prompt someone wrote, where the current turn starts, rather than a
 * tool's result or a note Claude Code added to the conversation by itself.
 */
export const isFounderPrompt = entry => {
  if (entry.type !== "user" || entry.isMeta) {
    return false;
  }

  const content = entry.message?.content;
  if (typeof content === "string") {
    return true;
  }

  return Array.isArray(content) && content.some(block => block.type === "text");
};
