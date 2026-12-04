import { z } from "zod";

import { personSchema } from "./person.schema";

export const personFrontmatterSchema = z.object({
  person: personSchema.optional()
});
