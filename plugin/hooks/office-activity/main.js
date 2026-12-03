import { ACTIVITY_PATH, OFFICE_SESSION_MARKER, POST_TIMEOUT_MS } from "./const.js";
import { findOfficeApiUrl } from "./find-office-api-url.js";
import { isOfficeUnreachable } from "./is-office-unreachable.js";
import { pickActivity } from "./pick-activity.js";
import { pickPromptImages } from "./pick-prompt-images.js";
import { pickSaidText } from "./pick-said-text.js";

if (!process.env[OFFICE_SESSION_MARKER]) {
  const chunks = [];
  for await (const chunk of process.stdin) {
    chunks.push(chunk);
  }

  const hookInput = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  const activity = {
    ...pickActivity(hookInput),
    ...pickSaidText(hookInput),
    ...(await pickPromptImages(hookInput))
  };
  const url = new URL(ACTIVITY_PATH, findOfficeApiUrl(process.env, process.env.CLAUDE_PROJECT_DIR));

  try {
    await fetch(url, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(activity),
      signal: AbortSignal.timeout(POST_TIMEOUT_MS)
    });
  } catch (error) {
    if (!isOfficeUnreachable(error)) {
      throw error;
    }
  }
}
