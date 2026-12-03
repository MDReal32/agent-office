import { z } from "zod";

import { agentFrontmatterSchema } from "../../floor-plan/schema/agent-frontmatter.schema";

/**
 * Claude Code lists an agent's tools as one comma-separated string; a YAML list is read as well.
 */
export const agentFileFrontmatterSchema = agentFrontmatterSchema.extend({
  description: z.string().optional(),
  model: z.string().trim().min(1).optional(),
  tools: z.union([z.string(), z.array(z.string())]).optional()
});
