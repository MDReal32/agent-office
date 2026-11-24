import { TRANSCRIPT_TAIL_BYTES } from "./const.mjs";
import { isFounderPrompt } from "./is-founder-prompt.mjs";
import { parseTranscriptLine } from "./parse-transcript-line.mjs";
import { promptTextOfEntry } from "./prompt-text-of-entry.mjs";
import { readFileTail } from "./read-file-tail.mjs";

/**
 * The transcript entry of the founder's latest prompt, when it is the prompt the hook was given:
 * the same prompt id, or the same text when Claude Code gave no id. Null when it is not written yet.
 */
export const findPromptEntry = (path, { promptId, prompt }) => {
  const tail = readFileTail(path, TRANSCRIPT_TAIL_BYTES);
  const lines = tail.text.split("\n");
  const entries = (tail.whole ? lines : lines.slice(1)).map(parseTranscriptLine).reverse();
  const latest = entries.find(entry => entry && !entry.isSidechain && isFounderPrompt(entry));
  if (!latest) {
    return null;
  }

  const matches = promptId ? latest.promptId === promptId : promptTextOfEntry(latest).trim() === prompt.trim();
  return matches ? latest : null;
};
