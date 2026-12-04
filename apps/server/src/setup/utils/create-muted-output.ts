import { Writable } from "node:stream";

/**
 * A stream that passes what is written to `output` except while muted, when a hidden answer's
 * typing goes nowhere.
 */
export const createMutedOutput = (output: Writable) => {
  let muted = false;
  const stream = new Writable({
    write: (chunk, encoding, callback) => {
      if (muted) {
        callback();
        return;
      }

      output.write(chunk, encoding, callback);
    }
  });

  return {
    stream,
    setMuted: (value: boolean) => {
      muted = value;
    }
  };
};
