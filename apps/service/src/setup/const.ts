/**
 * The agents the office ships, relative to the office's root, which setup writes into the workspace.
 */
export const STARTING_AGENTS_PATH = "apps/service/starting-agents";

/**
 * A sign-in code GitHub never issued: answering it tells a known client ID and secret, which GitHub
 * refuses only for the code, from a wrong pair, which it refuses for the credentials.
 */
export const GITHUB_CHECK_CODE = "agent-office-setup-check";

export const GITHUB_CHECK_TIMEOUT_MS = 10_000;

export const GITHUB_CHECK_RESULT = {
  accepted: "accepted",
  refused: "refused"
} as const;

export const GITHUB_ACCEPTED_ERRORS = ["bad_verification_code"];

export const GITHUB_REFUSED_ERRORS = ["incorrect_client_credentials", "Not Found"];

export const DATABASE_IGNORE_LINES = ["# The agent office's database", "agent-office.db", "agent-office.db-*"];

export const START_COMMAND = "yarn agent-office";
