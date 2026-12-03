import { buildGithubEndpoints } from "../../github/utils/build-github-endpoints";
import {
  GITHUB_ACCEPTED_ERRORS,
  GITHUB_CHECK_CODE,
  GITHUB_CHECK_RESULT,
  GITHUB_CHECK_TIMEOUT_MS,
  GITHUB_REFUSED_ERRORS
} from "../const";
import { GithubCheckFailedError } from "../errors/github-check-failed.error";
import { githubCheckResponseSchema } from "../schema/github-check-response.schema";
import type { GithubAppAnswers } from "../types/github-app-answers";
import type { GithubCheckResult } from "../types/github-check-result";

/**
 * Trades a code GitHub never issued for a token: GitHub refuses a wrong client ID or secret before it
 * looks at the code, so refusing only the code means the pair is right. Nobody has to sign in.
 */
export const checkGithubApp = async (host: string, app: GithubAppAnswers): Promise<GithubCheckResult> => {
  const response = await fetch(buildGithubEndpoints(host).accessTokenUrl, {
    method: "POST",
    headers: { Accept: "application/json", "Content-Type": "application/json" },
    body: JSON.stringify({
      client_id: app.githubClientId,
      client_secret: app.githubClientSecret,
      code: GITHUB_CHECK_CODE
    }),
    signal: AbortSignal.timeout(GITHUB_CHECK_TIMEOUT_MS)
  }).catch((error: unknown) => {
    throw new GithubCheckFailedError(host, String(error), { cause: error });
  });

  const { error } = githubCheckResponseSchema.parse(await response.json());
  if (error && GITHUB_ACCEPTED_ERRORS.includes(error)) {
    return GITHUB_CHECK_RESULT.accepted;
  }

  if (error && GITHUB_REFUSED_ERRORS.includes(error)) {
    return GITHUB_CHECK_RESULT.refused;
  }

  throw new GithubCheckFailedError(host, `it answered ${response.status} ${error ?? "without an error"}`);
};
