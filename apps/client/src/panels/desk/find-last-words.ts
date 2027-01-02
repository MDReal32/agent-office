import type { ChatEntry } from "../../office-state/types/chat-entry";
import { LAST_WORDS_MAX_LENGTH } from "./const";

const MARKDOWN_MARKS = /[*`#>]+|^\s*[-+]\s+/gm;

/**
 * The last thing somebody said in the chat, on one line and without Markdown's marks, or null when they said
 * nothing yet.
 */
export const findLastWords = (chat: ChatEntry[], actorId: string) => {
  const said = chat.findLast(entry => entry.actorId === actorId && entry.text.trim() !== "");
  if (!said) {
    return null;
  }
  const words = said.text.replace(MARKDOWN_MARKS, "").replace(/\s+/g, " ").trim();

  return words.length > LAST_WORDS_MAX_LENGTH ? `${words.slice(0, LAST_WORDS_MAX_LENGTH).trimEnd()}…` : words;
};
