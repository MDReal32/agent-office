import { ACTIVITY_FIELDS, TOOL_INPUT_FIELDS } from "./const.mjs";
import { pickFields } from "./pick-fields.mjs";

/**
 * Trims a hook's input to what the office draws, so a large tool input, such as a file being
 * written, is never sent.
 */
export const pickActivity = hookInput => {
  const activity = pickFields(hookInput, ACTIVITY_FIELDS);
  if (hookInput.tool_input && typeof hookInput.tool_input === "object") {
    const toolInput = pickFields(hookInput.tool_input, TOOL_INPUT_FIELDS);
    if (Object.keys(toolInput).length > 0) {
      activity.tool_input = toolInput;
    }
  }

  return activity;
};
