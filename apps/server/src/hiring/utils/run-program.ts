import { execFile } from "node:child_process";

import { PROGRAM_OUTPUT_MAX_BYTES } from "../const";
import { ProgramFailedError } from "../errors/program-failed.error";
import type { RunProgram } from "../types/run-program";

export const runProgram: RunProgram = (program, args, cwd) =>
  new Promise((resolve, reject) => {
    execFile(program, args, { cwd, maxBuffer: PROGRAM_OUTPUT_MAX_BYTES }, (error, stdout, stderr) => {
      if (error) {
        reject(new ProgramFailedError(program, args, stderr || error.message));
        return;
      }
      resolve(stdout.trim());
    });
  });
