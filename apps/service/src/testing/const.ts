import { join } from "node:path";

/**
 * The small workspace the e2e tests run the office inside, with its own `office.yml` and agents.
 */
export const TEST_WORKSPACE_ROOT = join(import.meta.dirname, "workspace");

export const STARTING_AGENTS_DIRECTORY = join(import.meta.dirname, "../../starting-agents");
