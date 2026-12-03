import { z } from "zod";

import { personFrontmatterSchema } from "./person-frontmatter.schema";

export const agentFrontmatterSchema = personFrontmatterSchema.extend({
  name: z.string().trim().min(1).optional(),
  department: z.string().trim().min(1).optional()
});
