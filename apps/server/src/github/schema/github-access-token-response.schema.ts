import { z } from "zod";

/**
 * GitHub answers a code it refuses with `200 OK` and an `error` field, not with an error status.
 */
export const githubAccessTokenResponseSchema = z.union([
  z.object({ access_token: z.string().min(1) }),
  z.object({ error: z.string() })
]);
