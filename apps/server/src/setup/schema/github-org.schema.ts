import { z } from "zod";

/**
 * A GitHub organization's login: letters, digits and single hyphens, as GitHub allows them.
 */
export const githubOrgSchema = z
  .string()
  .trim()
  .min(1, "The organization is needed.")
  .regex(/^[A-Za-z0-9](?:-?[A-Za-z0-9])*$/, "Use the organization's login, as in its GitHub address.");
