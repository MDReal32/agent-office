import { HEREDOC_MARKER } from "../const";

/**
 * Drops the text a shell command feeds to a heredoc, from the line after its marker up to the line
 * that closes it, and the markers themselves, so what is left is only what the shell would run.
 */
export const stripHeredocBodies = (command: string) => {
  const kept: string[] = [];
  const delimiters: string[] = [];

  for (const line of command.split("\n")) {
    if (delimiters.length > 0) {
      if (line.trim() === delimiters[0]) {
        delimiters.shift();
      }
      continue;
    }

    for (const marker of line.matchAll(HEREDOC_MARKER)) {
      delimiters.push(marker[2] ?? "");
    }
    kept.push(line.replace(HEREDOC_MARKER, "").trimEnd());
  }

  return kept.join("\n");
};
