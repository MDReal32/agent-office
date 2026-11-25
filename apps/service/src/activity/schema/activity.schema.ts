import { MAX_MESSAGE_IMAGES, PLAN_ITEM_STATUS } from "@example-org/office-api";
import { z } from "zod";

import { messageImageSchema } from "../../office/schema/message-image.schema";
import { ACTIVITY_EVENT, MAX_ACTIVITY_TEXT_LENGTH, MAX_PLAN_ITEMS } from "../const";

const text = z.string().max(MAX_ACTIVITY_TEXT_LENGTH);

const planSteps = z.array(z.object({ content: text, status: z.enum(PLAN_ITEM_STATUS) })).max(MAX_PLAN_ITEMS);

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
    prompt: text,
    prompt_images: z.array(messageImageSchema).max(MAX_MESSAGE_IMAGES).optional()
  }),
  activityBase.extend({
    hook_event_name: z.literal(ACTIVITY_EVENT.toolUsed),
    tool_name: z.string().min(1),
    tool_use_id: z.string().min(1),
    assistant_message_id: z.string().min(1).optional(),
    assistant_text: text.optional(),
    tool_input: z
      .object({
        prompt: text.optional(),
        description: text.optional(),
        subagent_type: z.string().optional(),
        message: text.optional(),
        items: planSteps.optional(),
        advance: z.boolean().optional(),
        done: z.array(z.number().int().positive()).optional(),
        start: z.number().int().positive().optional(),
        todos: planSteps.optional()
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
