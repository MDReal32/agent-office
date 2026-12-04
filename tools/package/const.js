import { join } from "node:path";

// TODO: pack the Rust executable per platform instead of the Nest build, in step 14 group 5 of the migration plan.

export const REPOSITORY_ROOT = join(import.meta.dirname, "..", "..");

/**
 * The office's package, under the project's own npm scope, since the unscoped name belongs to
 * another project. It provides the `agent-office` command.
 */
export const PACKAGE_NAME = "@agent-office/cli";

export const COMMAND_NAME = "agent-office";

export const OUTPUT_DIRECTORY = join(REPOSITORY_ROOT, "dist");

export const PACKAGE_DIRECTORY = join(OUTPUT_DIRECTORY, "cli");

export const SERVER_MANIFEST_FILE = join(REPOSITORY_ROOT, "apps/server/package.json");

/**
 * What the package holds, at the same paths as in this repository, so the office finds its files
 * the same way in both: its root is the folder holding the plugin's marketplace.
 */
export const PACKAGE_CONTENTS = [
  "apps/server/bin",
  "apps/server/build",
  "apps/server/starting-agents",
  "apps/client/build",
  "plugin/.claude-plugin",
  "plugin/hooks",
  ".claude-plugin/marketplace.json"
];

/**
 * Files inside those paths that only this repository needs.
 */
export const LEFT_OUT_FILE = /\.test\.js$/;

export const SERVER_BIN_PATH = "apps/server/bin/agent-office.js";

/**
 * The unscoped package people start with, `npm create agent-office`, which runs the office's setup.
 */
export const WRAPPER_NAME = "create-agent-office";

export const WRAPPER_DIRECTORY = join(OUTPUT_DIRECTORY, WRAPPER_NAME);

export const WRAPPER_SOURCE_DIRECTORY = join(import.meta.dirname, "wrapper");

export const WRAPPER_BIN_PATH = "bin/create-agent-office.js";
