import { TRANSCRIPT_TAIL_BYTES } from "./const.js";
import { isFounderPrompt } from "./is-founder-prompt.js";
import { parseTranscriptLine } from "./parse-transcript-line.js";
import { readFileTail } from "./read-file-tail.js";
import { textOfEntry } from "./text-of-entry.js";

/**
 * What the session last said to the founder in its current turn, read from the end of its
 * transcript: the text of its latest assistant message that has any, with that message's id, or null
 * when it has said nothing since the founder's prompt. Subagents' entries are skipped.
 */
export const readLatestAssistantText = path => {
  const tail = readFileTail(path, TRANSCRIPT_TAIL_BYTES);
  const lines = tail.text.split("\n");
  const entries = (tail.whole ? lines : lines.slice(1))
    .map(parseTranscriptLine)
    .filter(entry => entry && !entry.isSidechain);
  let said = null;

  for (const entry of entries.reverse()) {
    if (said) {
      if (entry.type === "assistant" && entry.message?.id === said.id) {
        said.text = [textOfEntry(entry), said.text].filter(Boolean).join("\n\n");
        continue;
      }
      return said;
    }
    if (isFounderPrompt(entry)) {
      return null;
    }
    const text = entry.type === "assistant" ? textOfEntry(entry) : "";
    if (text && entry.message?.id) {
      said = { id: entry.message.id, text };
    }
  }

  return said;
};
