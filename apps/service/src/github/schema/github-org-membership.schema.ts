import { z } from "zod";

export const githubOrgMembershipSchema = z.object({
  state: z.string()
});
