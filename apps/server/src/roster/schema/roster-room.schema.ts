import { ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

export const rosterRoomSchema = z.strictObject({
  id: z.string().regex(ROSTER_ID_PATTERN),
  departments: z
    .array(z.string().regex(ROSTER_ID_PATTERN))
    .refine(departments => new Set(departments).size === departments.length, "a department is listed twice")
});
