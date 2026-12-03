import { createInterface } from "node:readline";
import type { Readable, Writable } from "node:stream";

import { SetupStoppedError } from "../errors/setup-stopped.error";
import type { PendingLine } from "../types/pending-line";
import { createMutedOutput } from "./create-muted-output";

/**
 * One readline interface for the whole of setup. Lines typed or pasted before their question is
 * asked wait in a queue, since readline itself drops a line nobody is asking for. Ctrl+C or the end
 * of the input stops setup once the queued lines are used up; a closed interface can no longer show
 * a prompt, so the questions for those lines are written directly.
 */
export const createTerminalReader = (input: Readable, output: Writable) => {
  const mutedOutput = createMutedOutput(output);
  const reader = createInterface({
    input,
    output: mutedOutput.stream,
    terminal: "isTTY" in input && input.isTTY === true
  });
  const queuedLines: string[] = [];
  let pending: PendingLine | null = null;
  let closed = false;

  reader.on("line", line => {
    if (!pending) {
      queuedLines.push(line);
      return;
    }

    pending.resolve(line);
    pending = null;
  });
  reader.on("SIGINT", () => reader.close());
  reader.on("close", () => {
    closed = true;
    pending?.reject(new SetupStoppedError());
    pending = null;
  });

  const nextLine = () => {
    const queued = queuedLines.shift();
    if (queued !== undefined) {
      return Promise.resolve(queued);
    }

    if (closed) {
      return Promise.reject(new SetupStoppedError());
    }

    return new Promise<string>((resolve, reject) => {
      pending = { resolve, reject };
    });
  };

  const readLine = async (question: string, hidden: boolean) => {
    if (hidden || closed) {
      output.write(question);
      mutedOutput.setMuted(hidden);
    } else {
      reader.setPrompt(question);
      reader.prompt();
    }

    try {
      return await nextLine();
    } finally {
      if (hidden) {
        mutedOutput.setMuted(false);
        output.write("\n");
      }
    }
  };

  return { readLine, close: () => reader.close() };
};
