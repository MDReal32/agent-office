import type { z } from "zod";

import type { hireDescriptionSchema } from "../schema/hire-description.schema";

export type HireDescription = z.infer<typeof hireDescriptionSchema>;
