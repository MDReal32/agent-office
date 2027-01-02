import { join } from "node:path";

export const REPOSITORY_ROOT = join(import.meta.dirname, "..", "..");

/**
 * Where the packages are laid out and packed, apart from Cargo's builds in `dist/target`.
 */
export const PACKAGES_DIRECTORY = join(REPOSITORY_ROOT, "dist", "npm");

/**
 * The office's package, under the project's own npm scope, since the unscoped name belongs to
 * another project. It provides the `agent-office` command.
 */
export const CLI_PACKAGE_NAME = "@agent-office/cli";

/**
 * Claude Code's plugin, in a package of its own, since Claude Code takes the package's root for the
 * plugin's.
 */
export const PLUGIN_PACKAGE_NAME = "@agent-office/plugin";

/**
 * The unscoped package people start with, `npm create agent-office`, which runs the office's setup.
 */
export const WRAPPER_PACKAGE_NAME = "create-agent-office";

export const COMMAND_NAME = "agent-office";

export const LICENSE = "UNLICENSED";
