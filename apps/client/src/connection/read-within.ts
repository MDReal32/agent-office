import { StreamSilentError } from "./stream-silent-error";

/**
 * Reads the next chunk, or fails with `StreamSilentError` when none comes within `limitMs`.
 */
export const readWithin = async <T>(reader: ReadableStreamDefaultReader<T>, limitMs: number) => {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const silence = new Promise<never>((_, reject) => {
    timer = setTimeout(() => reject(new StreamSilentError(limitMs)), limitMs);
  });

  try {
    return await Promise.race([reader.read(), silence]);
  } finally {
    clearTimeout(timer);
  }
};
