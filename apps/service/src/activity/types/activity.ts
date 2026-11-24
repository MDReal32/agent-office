import type { z } from "zod";

import type { activitySchema } from "../schema/activity.schema";

export type Activity = z.infer<typeof activitySchema>;
