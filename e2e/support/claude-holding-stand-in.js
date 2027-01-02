import { spawn } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { setTimeout as wait } from "node:timers/promises";

/**
 * What has this stand-in keep its answer back. It is a command, so that the office hands it to the coordinator even while
 * it can't see how much of the plan is used, which it can't with the stand-in.
 */
const HELD_COMMAND = /(^|\n)(\[[^\]]+\] )?connect later\s*($|\n)/;
const HELD_FILE = join(import.meta.dirname, "held");
const RELEASE_FILE = join(import.meta.dirname, "release");
const LOOK_EVERY_MS = 100;

const standIn = spawn(process.execPath, [join(import.meta.dirname, "claude-stand-in.js"), ...process.argv.slice(2)], {
  stdio: ["pipe", "inherit", "inherit"]
});
standIn.on("exit", code => process.exit(code ?? 0));

const readText = content =>
  typeof content === "string" ? content : content.flatMap(({ text }) => (text ? [text] : [])).join("\n");

const isHeld = message => message.type === "user" && HELD_COMMAND.test(readText(message.message.content));

/**
 * The try office's stand-in for Claude Code, which thinks as long as a test wants about the owner's “connect later”: it
 * says `held` in its folder once that came, and hands it on once `release` is there. Everything else reaches the
 * stand-in at once, apart from what the owner said after it, which keeps its order.
 */
let owners = Promise.resolve();
for await (const line of createInterface({ input: process.stdin })) {
  const message = JSON.parse(line);
  if (message.type !== "user") {
    standIn.stdin.write(`${line}\n`);
    continue;
  }
  owners = owners.then(async () => {
    if (isHeld(message)) {
      writeFileSync(HELD_FILE, "");
      while (!existsSync(RELEASE_FILE)) {
        await wait(LOOK_EVERY_MS);
      }
    }
    standIn.stdin.write(`${line}\n`);
  });
}
await owners;
standIn.stdin.end();
