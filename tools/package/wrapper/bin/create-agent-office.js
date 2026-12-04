#!/usr/bin/env node

import { fileURLToPath } from "node:url";

const CLI_BIN = "@agent-office/cli/apps/server/bin/agent-office.js";

/**
 * `npm create agent-office`: runs `agent-office setup` from the `@agent-office/cli` this package
 * depends on, which sets the office up in the folder it runs in and installs the office there.
 */
const cliBin = fileURLToPath(import.meta.resolve(CLI_BIN));
process.argv.splice(1, process.argv.length, cliBin, "setup");
await import(cliBin);
