#!/usr/bin/env node

const SETUP_COMMAND = "setup";

const START_FLAGS = new Set(["--no-open"]);

/**
 * `agent-office setup` asks for the office's settings and saves them in the workspace's database;
 * `agent-office` starts the office with them and opens it in the browser, which `--no-open` skips.
 * Both run inside the workspace they are started from.
 */
const args = process.argv.slice(2);

if (args[0] === SETUP_COMMAND && args.length === 1) {
  await import("../build/agent-office.setup.js");
} else if (args.every(arg => START_FLAGS.has(arg))) {
  await import("../build/agent-office.server.js");
} else {
  process.stderr.write(
    `Unknown command "${args.join(" ")}". Run \`agent-office\` to start the office (\`--no-open\` keeps the browser closed), or \`agent-office setup\`.\n`
  );
  process.exitCode = 1;
}
