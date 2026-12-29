import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { REPOSITORY_ROOT } from "./const.js";

const VERSION_FILE = join(REPOSITORY_ROOT, "apps", "server", "src", "claude", "constants.rs");

/**
 * Puts the stand-in where the office keeps the Claude Code it is made for, so it downloads none and needs no account.
 */
export const installClaudeStandIn = home => {
  const version = readFileSync(VERSION_FILE, "utf8").match(/CLAUDE_CODE_VERSION: &str = "([^"]+)"/)?.[1];
  if (!version) {
    throw new Error(`${VERSION_FILE} doesn't name the version of Claude Code`);
  }
  const directory = join(home, ".agent-office", "claude", version);
  const standIn = readFileSync(join(import.meta.dirname, "claude-stand-in.js"), "utf8");
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, "package.json"), '{ "type": "module" }\n');
  writeFileSync(join(directory, "claude"), `#!${process.execPath}\n${standIn}`, { mode: 0o755 });
};
