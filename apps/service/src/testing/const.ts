import { join } from "node:path";

/**
 * The small workspace the e2e tests run the office inside, with its own `office.yml` and agents.
 */
export const TEST_WORKSPACE_ROOT = join(import.meta.dirname, "workspace");
