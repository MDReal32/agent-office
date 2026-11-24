import { z } from "zod";

import { ACTIVITY_EVENT, MAX_ACTIVITY_TEXT_LENGTH } from "../const";

const text = z.string().max(MAX_ACTIVITY_TEXT_LENGTH);

const activityBase = z.object({
  session_id: z.string().min(1),
  agent_id: z.string().min(1).optional(),
  agent_type: z.string().optional()
});

/**
 * The fields of a Claude Code hook's input the office reads, as `.claude/hooks/office-activity`
 * trims them. Anything else in the input is dropped.
 */
export const activitySchema = z.discriminatedUnion("hook_event_name", [
  activityBase.extend({
    hook_event_name: z.literal(ACTIVITY_EVENT.promptSubmitted),
    prompt_id: z.string().optional(),
    prompt: text
  }),
  activityBase.extend({
    hook_event_name: z.literal(ACTIVITY_EVENT.toolUsed),
    tool_name: z.string().min(1),
    tool_use_id: z.string().min(1),
    tool_input: z
      .object({
        prompt: text.optional(),
        description: text.optional(),
        subagent_type: z.string().optional(),
        message: text.optional()
      })
      .optional()
  }),
  activityBase.extend({
    hook_event_name: z.literal(ACTIVITY_EVENT.subagentStopped),
    agent_id: z.string().min(1),
    agent_type: z.string(),
    last_assistant_message: text.nullish()
  }),
  activityBase.extend({
    hook_event_name: z.literal(ACTIVITY_EVENT.turnStopped),
    last_assistant_message: text.nullish()
  }),
  activityBase.extend({
    hook_event_name: z.literal(ACTIVITY_EVENT.turnFailed)
  })
]);
