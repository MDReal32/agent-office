import type { z } from "zod";

import type { officeConfigSchema } from "../schema/office-config.schema";

export type OfficeConfig = z.output<typeof officeConfigSchema>;
