import { GENDER, HAIR_STYLE } from "@example-org/office-api";
import { z } from "zod";

import { HEX_COLOR } from "../const";

const colorSchema = z.string().regex(HEX_COLOR);

export const personFrontmatterSchema = z.object({
  person: z
    .object({
      name: z.string().trim().min(1),
      gender: z.enum(GENDER),
      look: z.object({
        skin: colorSchema,
        hair: z.enum(HAIR_STYLE),
        hairColor: colorSchema,
        top: colorSchema,
        bottom: colorSchema,
        glasses: z.boolean(),
        beard: z.boolean()
      })
    })
    .optional()
});
