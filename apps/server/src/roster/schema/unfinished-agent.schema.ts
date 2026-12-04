import { z } from "zod";

import { AGENT_INSTRUCTIONS_MAX_LENGTH } from "../const";

/**
 * An agent as the page's form holds it, which may still be half filled in: it is only shown to Claude,
 * never saved, so its fields are checked for their kind and size but not their content.
 */
export const unfinishedAgentSchema = z.strictObject({
  id: z.string().max(200),
  description: z.string().max(AGENT_INSTRUCTIONS_MAX_LENGTH),
  department: z.string().max(200).nullable(),
  model: z.string().max(200).nullable(),
  tools: z.array(z.string().max(200)).max(100),
  person: z
    .strictObject({
      name: z.string().max(200),
      gender: z.string().max(20),
      look: z.strictObject({
        skin: z.string().max(20),
        hair: z.string().max(20),
        hairColor: z.string().max(20),
        top: z.string().max(20),
        bottom: z.string().max(20),
        glasses: z.boolean(),
        beard: z.boolean()
      })
    })
    .nullable(),
  instructions: z.string().max(AGENT_INSTRUCTIONS_MAX_LENGTH)
});
