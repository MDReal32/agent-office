import { ACTIVITY_FIELDS, PLAN_INPUT_FIELDS, PLAN_TOOLS, TOOL_INPUT_FIELDS } from "./const.mjs";
import { pickFields } from "./pick-fields.mjs";

/**
 * Trims a hook's input to what the office draws, so a large tool input, such as a file being
 * written, is never sent. A plan tool's steps are kept, so the office can show the task list.
 */
export const pickActivity = hookInput => {
  const activity = pickFields(hookInput, ACTIVITY_FIELDS);
  if (hookInput.tool_input && typeof hookInput.tool_input === "object") {
    const fields = PLAN_TOOLS.includes(hookInput.tool_name)
      ? [...TOOL_INPUT_FIELDS, ...PLAN_INPUT_FIELDS]
      : TOOL_INPUT_FIELDS;
    const toolInput = pickFields(hookInput.tool_input, fields);
    if (Object.keys(toolInput).length > 0) {
      activity.tool_input = toolInput;
    }
  }

  return activity;
};
