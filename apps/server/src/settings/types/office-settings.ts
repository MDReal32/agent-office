import type { z } from "zod";

import type { officeSettingsSchema } from "../schema/office-settings.schema";

export type OfficeSettings = z.output<typeof officeSettingsSchema>;
