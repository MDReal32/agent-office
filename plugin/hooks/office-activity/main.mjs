import {
  ACTIVITY_PATH,
  DEFAULT_OFFICE_API_URL,
  OFFICE_API_URL_VARIABLE,
  OFFICE_SESSION_MARKER,
  POST_TIMEOUT_MS
} from "./const.mjs";
import { isOfficeUnreachable } from "./is-office-unreachable.mjs";
import { pickActivity } from "./pick-activity.mjs";
import { pickPromptImages } from "./pick-prompt-images.mjs";
import { pickSaidText } from "./pick-said-text.mjs";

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
  const url = new URL(ACTIVITY_PATH, process.env[OFFICE_API_URL_VARIABLE] ?? DEFAULT_OFFICE_API_URL);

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
