import type { z } from "zod";

import type { activitySchema } from "../schema/activity.schema";

type ToolInput = NonNullable<Extract<z.infer<typeof activitySchema>, { tool_name: string }>["tool_input"]>;

/**
 * A change the desktop app's plan tool makes to a task list: new steps, or steps moved on by
 * position, 1-based.
 */
export type PlanChange = Pick<ToolInput, "items" | "advance" | "done" | "start">;
