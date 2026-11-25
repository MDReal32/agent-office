import { Logger } from "@nestjs/common";

import { GITHUB_REQUEST_TIMEOUT_MS } from "../const";
import { GithubUnavailableException } from "../exceptions/github-unavailable.exception";

const logger = new Logger("GithubClient");

/**
 * A timeout or a network failure becomes `GithubUnavailableException`, so a slow or unreachable
 * GitHub fails the sign-in quickly instead of holding the request open.
 */
export const fetchGithub = async (url: string, init: RequestInit) => {
  try {
    return await fetch(url, { ...init, signal: AbortSignal.timeout(GITHUB_REQUEST_TIMEOUT_MS) });
  } catch (error) {
    logger.error(`GitHub request to ${new URL(url).pathname} failed: ${String(error)}`);
    throw new GithubUnavailableException();
  }
};
