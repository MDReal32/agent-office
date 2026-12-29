import { join } from "node:path";

export const REPOSITORY_ROOT = join(import.meta.dirname, "..", "..");

export const OFFICE_EXECUTABLE = join(REPOSITORY_ROOT, "dist", "target", "debug", "agent-office");

/** The workspace the server's own tests use. */
export const EXAMPLE_WORKSPACE = join(REPOSITORY_ROOT, "apps", "server", "src", "testing", "workspace");

export const OWNER_LOGIN = "octocat";

export const SESSION_LENGTH_MS = 12 * 60 * 60 * 1000;

export const START_LIMIT_MS = 60_000;
