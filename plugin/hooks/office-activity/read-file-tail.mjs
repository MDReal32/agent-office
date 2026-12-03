import { closeSync, fstatSync, openSync, readSync } from "node:fs";

/**
 * The last `maxBytes` of a file as text, and whether that is the whole file.
 */
export const readFileTail = (path, maxBytes) => {
  const file = openSync(path, "r");
  try {
    const size = fstatSync(file).size;
    const length = Math.min(size, maxBytes);
    const buffer = Buffer.alloc(length);
    readSync(file, buffer, 0, length, size - length);

    return { text: buffer.toString("utf8"), whole: length === size };
  } finally {
    closeSync(file);
  }
};
