import type { GITHUB_CHECK_RESULT } from "../const";

export type GithubCheckResult = (typeof GITHUB_CHECK_RESULT)[keyof typeof GITHUB_CHECK_RESULT];
