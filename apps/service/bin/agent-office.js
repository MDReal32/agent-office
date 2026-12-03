#!/usr/bin/env node

const SETUP_COMMAND = "setup";

/**
 * `agent-office setup` asks for the office's settings and saves them in the workspace's database;
 * `agent-office` starts the office with them. Both run inside the workspace they are started from.
 */
const [command] = process.argv.slice(2);

if (command === SETUP_COMMAND) {
  await import("../build/agent-office.setup.js");
} else if (command === undefined) {
  await import("../build/agent-office.service.js");
} else {
  process.stderr.write(
    `Unknown command "${command}". Run \`agent-office\` to start the office, or \`agent-office setup\`.\n`
  );
  process.exitCode = 1;
}
