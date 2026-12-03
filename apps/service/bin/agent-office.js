#!/usr/bin/env node
import { existsSync } from "node:fs";
import { join } from "node:path";

import { findWorkspaceRoot } from "./find-workspace-root.js";

/**
 * Starts the built office inside the workspace it is run from, with the settings in that workspace's
 * `.env`, such as `AGENT_OFFICE_URL` and the GitHub App's. A variable already set in the environment wins
 * over the file. Outside a workspace the service itself refuses to start and says why.
 */
const workspaceRoot = findWorkspaceRoot(process.cwd());
const workspaceEnvFile = workspaceRoot ? join(workspaceRoot, ".env") : null;

if (workspaceEnvFile && existsSync(workspaceEnvFile)) {
  process.loadEnvFile(workspaceEnvFile);
}

await import("../build/agent-office.service.js");
