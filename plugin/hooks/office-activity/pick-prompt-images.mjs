import { setTimeout as sleep } from "node:timers/promises";

import { PROMPT_ENTRY_POLL_MS, PROMPT_ENTRY_WAIT_MS } from "./const.mjs";
import { findPromptEntry } from "./find-prompt-entry.mjs";
import { imagesOfEntry } from "./images-of-entry.mjs";

/**
 * The images the founder sent with a session's prompt, which the hook's input leaves out, read from
 * the prompt's entry in the transcript once Claude Code has written it. Nothing for a prompt without
 * images, a subagent, or another hook event.
 */
export const pickPromptImages = async (hookInput, waitMs = PROMPT_ENTRY_WAIT_MS) => {
  if (hookInput.hook_event_name !== "UserPromptSubmit" || hookInput.agent_id || !hookInput.transcript_path) {
    return {};
  }

  const wanted = { promptId: hookInput.prompt_id, prompt: hookInput.prompt ?? "" };
  for (let waited = 0; ; waited += PROMPT_ENTRY_POLL_MS) {
    const entry = findPromptEntry(hookInput.transcript_path, wanted);
    if (entry) {
      const images = imagesOfEntry(entry);
      return images.length > 0 ? { prompt_images: images } : {};
    }
    if (waited >= waitMs) {
      return {};
    }

    await sleep(PROMPT_ENTRY_POLL_MS);
  }
};
