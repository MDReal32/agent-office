#!/usr/bin/env node

import { spawnSync } from "node:child_process";
import { createRequire } from "node:module";

const PLATFORM = `${process.platform}-${process.arch}`;
const IS_WINDOWS = process.platform === "win32";
const EXECUTABLE = `@agent-office/cli-${PLATFORM}/bin/agent-office${IS_WINDOWS ? ".exe" : ""}`;

const findExecutable = () => {
  try {
    return createRequire(import.meta.url).resolve(EXECUTABLE);
  } catch (error) {
    if (error.code !== "MODULE_NOT_FOUND") {
      throw error;
    }

    return null;
  }
};

/**
 * Hands over to the office's own executable. Where Node can, the executable takes this process's place,
 * so no Node stays in memory while the office runs.
 */
const run = (executable, args) => {
  if (process.execve && !IS_WINDOWS) {
    process.execve(executable, [executable, ...args], process.env);
  }
  const { status, error } = spawnSync(executable, args, { stdio: "inherit" });
  if (error) {
    throw error;
  }
  process.exitCode = status ?? 1;
};

const executable = findExecutable();
if (executable) {
  run(executable, process.argv.slice(2));
} else {
  process.stderr.write(
    `This version of the agent office has no executable for ${PLATFORM}, or it was installed without its optional dependencies.\n`
  );
  process.exitCode = 1;
}
