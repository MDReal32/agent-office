import { readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/**
 * Puts `claude-holding-stand-in.js` in front of the stand-in that `installClaudeStandIn` put in `home`, so that the
 * coordinator can be kept answering. Answers where it says that it holds an answer, and where to let that go.
 */
export const installHoldingStandIn = home => {
  const versions = join(home, ".agent-office", "claude");
  const [version] = readdirSync(versions);
  const directory = join(versions, version);
  const holding = readFileSync(join(import.meta.dirname, "claude-holding-stand-in.js"), "utf8");
  renameSync(join(directory, "claude"), join(directory, "claude-stand-in.js"));
  writeFileSync(join(directory, "claude"), `#!${process.execPath}\n${holding}`, { mode: 0o755 });

  return { heldFile: join(directory, "held"), releaseFile: join(directory, "release") };
};
