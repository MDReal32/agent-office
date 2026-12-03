#!/usr/bin/env node
import { existsSync } from "node:fs";
import { join } from "node:path";

/**
 * Starts the built office inside the workspace it is run from. The office's own `.env`, at the root of
 * its checkout, holds its settings until `agent-office setup` keeps them; a workspace's `.env` is never
 * read. A variable already set in the environment wins over the file.
 */
const OFFICE_ENV_FILE = join(import.meta.dirname, "..", "..", "..", ".env");

if (existsSync(OFFICE_ENV_FILE)) {
  process.loadEnvFile(OFFICE_ENV_FILE);
}

await import("../build/agent-office.service.js");
