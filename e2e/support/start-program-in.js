import { spawn } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";

import { ANSWER_LIMIT_MS, POLL_MS } from "./const.js";

/** A program the owner left running in a folder, as a dev server or a terminal is, until something ends it. */
export const startProgramIn = folder => {
  const program = spawn("sleep", ["600"], { cwd: folder, stdio: "ignore" });
  const hasEnded = () => program.exitCode !== null || program.signalCode !== null;

  return {
    hasEnded,
    waitForEnd: async (limit = ANSWER_LIMIT_MS) => {
      const deadline = Date.now() + limit;
      while (!hasEnded() && Date.now() < deadline) {
        await wait(POLL_MS);
      }

      return hasEnded();
    },
    stop: () => {
      if (!hasEnded()) {
        program.kill("SIGKILL");
      }
    }
  };
};
