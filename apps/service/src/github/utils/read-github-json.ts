import { Logger } from "@nestjs/common";
import type { z } from "zod";

import { GithubUnavailableException } from "../exceptions/github-unavailable.exception";

const logger = new Logger("GithubClient");

export const readGithubJson = async <Schema extends z.ZodType>(response: Response, schema: Schema) => {
  if (!response.ok) {
    logger.error(`GitHub answered ${response.status} to ${response.url}`);
    throw new GithubUnavailableException();
  }

  const parsed = schema.safeParse(await response.json().catch(() => undefined));
  if (!parsed.success) {
    logger.error(`GitHub answered ${response.url} in an unexpected shape`);
    throw new GithubUnavailableException();
  }

  return parsed.data;
};
