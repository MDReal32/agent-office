import type { z } from "zod";

/**
 * Names the first wrong field the way it is written in `office.yml`, such as `writers.hr-policy.paths`.
 */
export const describeConfigIssue = (error: z.ZodError) => {
  const [issue] = error.issues;
  if (!issue) {
    return error.message;
  }

  const field = issue.path.map(String).join(".");
  return field === "" ? issue.message : `${field}: ${issue.message}`;
};
