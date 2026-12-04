import { z } from "zod";

import { hireDescriptionSchema } from "./hire-description.schema";

/**
 * Claude Code refuses zod's default JSON Schema draft, 2020-12, so the schema targets draft-07.
 */
export const HIRE_DESCRIPTION_JSON_SCHEMA = z.toJSONSchema(hireDescriptionSchema, { target: "draft-07" });
