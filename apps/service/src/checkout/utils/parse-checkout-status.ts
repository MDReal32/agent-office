import {
  BRANCH_HEADER_PREFIX,
  BRANCH_UPSTREAM_SEPARATOR,
  DETACHED_HEAD_HEADER,
  GONE_UPSTREAM_PATTERN,
  UNPUSHED_COMMITS_PATTERN,
  UNTRACKED_STATUS
} from "../const";

/**
 * Reads the output of `git status --porcelain=v1 --branch` into the reasons the checkout is not
 * free: changes not committed, files not tracked, a detached HEAD, a branch without an upstream (or
 * whose upstream is gone) and commits not pushed. An empty list means it is free.
 */
export const parseCheckoutStatus = (output: string) => {
  const lines = output.split("\n").filter(line => line.trim() !== "");
  const header = lines.find(line => line.startsWith(BRANCH_HEADER_PREFIX));
  const changes = lines.filter(line => !line.startsWith(BRANCH_HEADER_PREFIX));
  const reasons: string[] = [];

  if (changes.some(line => !line.startsWith(UNTRACKED_STATUS))) {
    reasons.push("the checkout has uncommitted changes");
  }
  if (changes.some(line => line.startsWith(UNTRACKED_STATUS))) {
    reasons.push("the checkout has untracked files");
  }
  if (header === undefined) {
    return reasons;
  }

  const branch = header.slice(BRANCH_HEADER_PREFIX.length);
  if (branch.startsWith(DETACHED_HEAD_HEADER)) {
    reasons.push("HEAD is detached");
    return reasons;
  }
  if (!branch.includes(BRANCH_UPSTREAM_SEPARATOR) || GONE_UPSTREAM_PATTERN.test(branch)) {
    reasons.push("the branch has no upstream");
    return reasons;
  }
  if (UNPUSHED_COMMITS_PATTERN.test(branch)) {
    reasons.push("the branch has commits that are not pushed");
  }

  return reasons;
};
